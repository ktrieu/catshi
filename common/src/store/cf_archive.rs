use serde::{Deserialize, Serialize};
use sqlx::{query, types::JsonValue};
use trait_variant::make;

use crate::store::DbExecutor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QuestionResult {
    Cat,
    Fish,
    Egg,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CfArchiveEntry {
    pub id: i32,
    pub game_number: i32,
    pub message_id: String,
    pub results: [QuestionResult; 10],
    pub posted_at: i64,
    pub user_id: i32,
    pub grouped: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CreateCfArchiveEntry {
    pub game_number: i32,
    pub message_id: String,
    pub results: [QuestionResult; 10],
    pub posted_at: i64,
    pub user_id: i32,
    pub grouped: bool,
}

#[make(Send)]
pub trait CfArchiveStore {
    async fn bulk_insert(
        &self,
        db: &mut impl DbExecutor,
        entries: Vec<CreateCfArchiveEntry>,
    ) -> anyhow::Result<()>;
}

#[derive(Debug, Clone)]
pub struct DbCfArchiveStore {}

impl CfArchiveStore for DbCfArchiveStore {
    async fn bulk_insert(
        &self,
        db: &mut impl DbExecutor,
        entries: Vec<CreateCfArchiveEntry>,
    ) -> anyhow::Result<()> {
        // Split into per column arrays then insert via UNNEST
        let mut game_numbers: Vec<i32> = Vec::new();
        let mut message_ids: Vec<String> = Vec::new();
        let mut results: Vec<JsonValue> = Vec::new();
        let mut posted_ats: Vec<i64> = Vec::new();
        let mut user_ids: Vec<i32> = Vec::new();
        let mut groupeds: Vec<bool> = Vec::new();

        for e in entries {
            game_numbers.push(e.game_number);
            message_ids.push(e.message_id);
            results.push(serde_json::to_value(e.results)?);
            posted_ats.push(e.posted_at);
            user_ids.push(e.user_id);
            groupeds.push(e.grouped);
        }

        query!(
            r#"
                INSERT INTO cf_archive (game_number, message_id, results, posted_at, grouped, user_id)
                SELECT
                    game_number,
                    message_id,
                    results,
                    to_timestamp(posted_at),
                    grouped,
                    user_id
                FROM UNNEST(
                    $1::INT[],
                    $2::TEXT[],
                    $3::JSONB[],
                    $4::BIGINT[],
                    $5::BOOL[],
                    $6::INT[]
                ) AS t(game_number, message_id, results, posted_at, grouped, user_id)
                ON CONFLICT (game_number, message_id, user_id) 
                DO UPDATE SET
                    results = EXCLUDED.results,
                    posted_at = EXCLUDED.posted_at,
                    grouped = EXCLUDED.grouped;
            "#,
            &game_numbers,
            &message_ids,
            &results,
            &posted_ats,
            &groupeds,
            &user_ids
        )
        .execute(db.psql())
        .await?;

        Ok(())
    }
}
