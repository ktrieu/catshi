use serde::{Deserialize, Serialize};
use sqlx::{
    query, query_as,
    types::{Json, JsonValue},
};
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

#[derive(Debug, Clone, PartialEq)]
pub struct CfArchiveGameSummary {
    pub game_number: i32,
    pub unique_players: i64,
    pub avg_score: f64,
    pub median_score: f64,
    pub max_score: f64,
    pub has_group: bool,
    pub played_by_user: bool,
}

#[derive(sqlx::FromRow)]
struct CfArchiveRow {
    id: i32,
    game_number: i32,
    message_id: String,
    results: Json<[QuestionResult; 10]>,
    posted_at: i64,
    user_id: i32,
    grouped: bool,
}

impl From<CfArchiveRow> for CfArchiveEntry {
    fn from(row: CfArchiveRow) -> Self {
        Self {
            id: row.id,
            game_number: row.game_number,
            message_id: row.message_id,
            results: row.results.0,
            posted_at: row.posted_at,
            user_id: row.user_id,
            grouped: row.grouped,
        }
    }
}

#[make(Send)]
pub trait CfArchiveStore {
    async fn bulk_insert(
        &self,
        db: &mut impl DbExecutor,
        entries: Vec<CreateCfArchiveEntry>,
    ) -> anyhow::Result<()>;

    async fn list_game_summaries(
        &self,
        db: &mut impl DbExecutor,
        user_id: i32,
    ) -> anyhow::Result<Vec<CfArchiveGameSummary>>;

    async fn get_by_game_number(
        &self,
        db: &mut impl DbExecutor,
        game_number: i32,
    ) -> anyhow::Result<Vec<CfArchiveEntry>>;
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

    async fn list_game_summaries(
        &self,
        db: &mut impl DbExecutor,
        user_id: i32,
    ) -> anyhow::Result<Vec<CfArchiveGameSummary>> {
        let summaries = query_as!(
            CfArchiveGameSummary,
            r#"
            SELECT
                game_number,
                COUNT(DISTINCT user_id) AS "unique_players!",
                AVG(scores.score)::FLOAT8 AS "avg_score!",
                PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY scores.score::FLOAT8) AS "median_score!",
                MAX(scores.score)::FLOAT8 AS "max_score!",
                BOOL_OR(grouped) AS "has_group!",
                BOOL_OR(user_id = $1) AS "played_by_user!"
            FROM cf_archive
            CROSS JOIN LATERAL (
                SELECT SUM(
                    CASE result
                        WHEN 'cat' THEN 1
                        WHEN 'egg' THEN 0.5
                        ELSE 0
                    END
                ) AS score
                FROM jsonb_array_elements_text(results) AS result
            ) AS scores
            GROUP BY game_number
            ORDER BY game_number DESC
            "#,
            user_id,
        )
        .fetch_all(db.psql())
        .await?;

        Ok(summaries)
    }

    async fn get_by_game_number(
        &self,
        db: &mut impl DbExecutor,
        game_number: i32,
    ) -> anyhow::Result<Vec<CfArchiveEntry>> {
        let rows = query_as!(
            CfArchiveRow,
            r#"
            SELECT
                id,
                game_number,
                message_id,
                results AS "results: Json<[QuestionResult; 10]>",
                EXTRACT(EPOCH FROM posted_at)::BIGINT AS "posted_at!",
                user_id,
                grouped
            FROM cf_archive
            WHERE game_number = $1
            "#,
            game_number,
        )
        .fetch_all(db.psql())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }
}
