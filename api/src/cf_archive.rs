use axum::{Json, extract::State};
use common::store::cf_archive::{CfArchiveGameSummary, CfArchiveStore};
use serde::Serialize;

use crate::{auth::CurrentUser, error::HandlerResult, state::AppState};

#[derive(Debug, Clone, Serialize)]
pub struct GameSummaryResponse {
    game_number: i32,
    unique_players: i64,
    avg_score: f64,
}

impl From<CfArchiveGameSummary> for GameSummaryResponse {
    fn from(value: CfArchiveGameSummary) -> Self {
        Self {
            game_number: value.game_number,
            unique_players: value.unique_players,
            avg_score: value.avg_score,
        }
    }
}

pub async fn list_game_summaries(
    State(state): State<AppState>,
    _user: CurrentUser,
) -> HandlerResult<Json<Vec<GameSummaryResponse>>> {
    let mut conn = state.db.conn().await?;

    let summaries = state
        .cf_archive_store
        .list_game_summaries(&mut conn)
        .await?;

    Ok(Json(summaries.into_iter().map(Into::into).collect()))
}
