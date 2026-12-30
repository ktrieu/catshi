use anyhow::{Context, bail};
use async_stream::try_stream;
use log::info;
use serenity::all::{GenericChannelId, GetMessages, Message, MessageId, Timestamp, Token, User};
use serenity::futures::{Stream, StreamExt, pin_mut};
use serenity::http::Http;

use crate::parse::{ParseResult, parse_message};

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
    messages: Vec<String>,
    _result: ParseResult,
    user: User,
}

pub async fn run(
    channel_id: GenericChannelId,
    after: Option<Timestamp>,
    limit: Option<u64>,
) -> anyhow::Result<()> {
    let http = Http::new(Token::from_env("DISCORD_TOKEN").context("DISCORD_TOKEN should be set")?);

    let cursor = match after {
        Some(timestamp) => snowflake_after(timestamp)?,
        None => MessageId::new(1),
    };

    let msg_stream = channel_messages(&http, channel_id, cursor).peekable();

    pin_mut!(msg_stream);

    let mut processed = 0;
    let mut state: Option<StreamState> = None;

    let mut states: Vec<StreamState> = Vec::new();

    while let Some(next) = msg_stream.next().await {
        // Only break on limit if we're not in the middle of processing something
        if let Some(l) = limit
            && state.is_none()
            && processed >= l
        {
            break;
        }

        let msg = next?;
        let parsed = parse_message(&msg.content);

        if let Some(p) = parsed {
            if let Some(s) = state {
                states.push(s);
            }
            state = Some(StreamState {
                messages: vec![p.message.clone()],
                _result: p,
                user: msg.author,
            });
        } else if let Some(s) = &mut state {
            if s.user != msg.author {
                states.push(state.take().unwrap());
            } else {
                s.messages.push(msg.content.to_string());
            }
        }

        processed += 1;
    }

    if let Some(s) = state {
        states.push(s);
    }

    // TODO: process
    info!("found {} games", states.len());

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
