use anyhow::{Context, bail};
use log::info;
use serenity::all::{GenericChannelId, GetMessages, Message, MessageId, Timestamp, Token};
use serenity::http::Http;

const DISCORD_EPOCH_MS: i64 = 1_420_070_400_000;
const PAGE_SIZE: u64 = 100;

fn snowflake_after(timestamp: Timestamp) -> anyhow::Result<MessageId> {
    let ms = timestamp.unix_timestamp_millis() - DISCORD_EPOCH_MS;
    if ms < 0 {
        bail!("--after must not be earlier than 2015-01-01T00:00:00Z");
    }

    Ok(MessageId::new(((ms as u64) << 22).max(1)))
}

async fn process(_message: &Message) -> anyhow::Result<()> {
    Ok(())
}

pub async fn run(
    channel_id: GenericChannelId,
    after: Option<Timestamp>,
    limit: Option<u64>,
) -> anyhow::Result<()> {
    let http = Http::new(Token::from_env("DISCORD_TOKEN").context("DISCORD_TOKEN should be set")?);

    let mut cursor = match after {
        Some(timestamp) => snowflake_after(timestamp)?,
        None => MessageId::new(1),
    };
    let mut last_processed: Option<MessageId> = None;
    let mut processed: u64 = 0;

    loop {
        let page_size = match limit {
            Some(limit) => PAGE_SIZE.min(limit - processed),
            None => PAGE_SIZE,
        };
        if page_size == 0 {
            break;
        }

        let mut messages = channel_id
            .messages(
                &http,
                GetMessages::new().after(cursor).limit(page_size as u8),
            )
            .await
            .context("fetching channel messages should succeed")?;
        messages.sort_by_key(|m| m.id);

        for message in &messages {
            process(message).await?;
            cursor = message.id;
            last_processed = Some(message.id);
            processed += 1;
        }

        info!(
            "Processed {processed} messages, up to {}",
            cursor.created_at()
        );

        if (messages.len() as u64) < page_size {
            break;
        }
    }

    match (last_processed, after) {
        (Some(id), _) => println!("{}", id.created_at()),
        (None, Some(after)) => println!("{after}"),
        (None, None) => {}
    }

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
