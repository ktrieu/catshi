use std::collections::{HashMap, HashSet};
use std::env;

use anyhow::{Context, anyhow, bail};
use async_stream::try_stream;
use common::store::CatshiDb;
use common::store::cf_archive::{CfArchiveStore, CreateCfArchiveEntry, DbCfArchiveStore};
use common::store::user::{DbUser, DbUserStore, UserStore};
use log::{info, warn};
use serenity::all::{
    GenericChannelId, GetMessages, Message, MessageId, Timestamp, Token, User, UserId,
};
use serenity::futures::{Stream, StreamExt, pin_mut};
use serenity::http::Http;

use crate::parse::{ParseResult, is_group_cf, parse_message};

const DISCORD_EPOCH_MS: i64 = 1_420_070_400_000;
const PAGE_SIZE: u64 = 100;

fn snowflake_after(timestamp: Timestamp) -> anyhow::Result<MessageId> {
    let ms = timestamp.unix_timestamp_millis() - DISCORD_EPOCH_MS;
    if ms < 0 {
        bail!("--after must not be earlier than 2015-01-01T00:00:00Z");
    }

    Ok(MessageId::new(((ms as u64) << 22).max(1)))
}
fn channel_messages(
    http: &Http,
    channel_id: GenericChannelId,
    cursor: MessageId,
) -> impl Stream<Item = Result<Message, anyhow::Error>> {
    try_stream! {
        let mut cursor = cursor;
        loop {
            let mut messages = channel_id
                .messages(
                    &http,
                    GetMessages::new().after(cursor).limit(PAGE_SIZE as u8),
                )
                .await
                .context("fetching channel messages should succeed")?;
            if messages.len() == 0 {
                break;
            }
            messages.sort_by_key(|m| m.id);


            for message in messages {
                cursor = message.id;
                yield message;
            }
        }
    }
}

#[derive(Debug)]
struct StreamState {
    init_message: Message,
    messages: Vec<String>,
    result: ParseResult,
    user: User,
}

fn state_to_row(
    state: &StreamState,
    users_map: &HashMap<String, DbUser>,
) -> anyhow::Result<CreateCfArchiveEntry> {
    let game_number = state.result.game_number.parse::<i32>()?;

    let discord_id = state.user.id.to_string();

    let user = users_map
        .get(&discord_id)
        .ok_or(anyhow!("no matching DB user found for {discord_id}"))?;

    Ok(CreateCfArchiveEntry {
        game_number,
        message_id: state.init_message.id.to_string(),
        posted_at: state.init_message.timestamp.unix_timestamp(),
        results: state.result.results,
        user_id: user.id,
        grouped: is_group_cf(&state.result.headline, &state.messages),
    })
}

pub async fn run(
    channel_id: GenericChannelId,
    after: Option<Timestamp>,
    limit: Option<u64>,
) -> anyhow::Result<()> {
    let http = Http::new(Token::from_env("DISCORD_TOKEN").context("DISCORD_TOKEN should be set")?);
    let pg_url = env::var("POSTGRES_URL").context("POSTGRES_URL should be set")?;

    let cursor = match after {
        Some(timestamp) => snowflake_after(timestamp)?,
        None => MessageId::new(1),
    };

    let msg_stream = channel_messages(&http, channel_id, cursor).peekable();

    pin_mut!(msg_stream);

    let mut processed = 0;
    let mut state: Option<StreamState> = None;
    let mut last_ts = Timestamp::from_unix_timestamp(0).unwrap();

    let mut states: Vec<StreamState> = Vec::new();
    let mut discord_ids: HashSet<UserId> = HashSet::new();

    while let Some(next) = msg_stream.next().await {
        // Only break on limit if we're not in the middle of processing something
        if let Some(l) = limit
            && state.is_none()
            && processed >= l
        {
            break;
        }

        let msg = next?;
        let parsed = parse_message(&msg.content).unwrap_or_else(|e| {
            warn!("skipping malformed game message {}: {e:#}", msg.id);
            None
        });

        if let Some(p) = parsed {
            if let Some(s) = state {
                states.push(s);
            }
            state = Some(StreamState {
                init_message: msg.clone(),
                messages: vec![p.message.clone()],
                result: p,
                user: msg.author.clone(),
            });
            discord_ids.insert(msg.author.id);
        } else if let Some(s) = &mut state {
            if s.user != msg.author {
                states.push(state.take().unwrap());
            } else {
                s.messages.push(msg.content.to_string());
            }
        }

        processed += 1;
        last_ts = msg.timestamp;
    }

    if let Some(s) = state {
        states.push(s);
    }

    let mut tx = CatshiDb::new(&pg_url).await?.begin().await?;

    info!("found {} games", states.len());
    let user_store = DbUserStore {};
    let users_flat = user_store
        .get_by_discord_ids(&mut tx, discord_ids.into_iter().collect())
        .await?;

    let users_map: HashMap<String, DbUser> = users_flat
        .into_iter()
        .map(|u| (u.discord_id.clone(), u))
        .collect();

    let rows: Vec<CreateCfArchiveEntry> = states
        .into_iter()
        .map(|s| {
            state_to_row(&s, &users_map)
                .with_context(|| format!("failed to process message {}", s.init_message.id))
        })
        .collect::<anyhow::Result<Vec<CreateCfArchiveEntry>>>()?;

    let cf_archive_store = DbCfArchiveStore {};
    cf_archive_store.bulk_insert(&mut tx, rows).await?;

    tx.commit().await?;

    info!("processing completed. last msg ts: {}", last_ts.to_string());

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snowflake_after_round_trips_timestamp() {
        let timestamp = Timestamp::parse("2016-04-30T11:18:25.796Z").unwrap();
        let id = snowflake_after(timestamp).unwrap();

        assert_eq!(id.created_at(), timestamp);
        assert!(id < MessageId::new(175928847299117063));
        assert_eq!(id.get() & ((1 << 22) - 1), 0);
    }

    #[test]
    fn snowflake_after_rejects_pre_discord_timestamps() {
        let timestamp = Timestamp::parse("2014-12-31T23:59:59Z").unwrap();

        assert!(snowflake_after(timestamp).is_err());
    }
}
