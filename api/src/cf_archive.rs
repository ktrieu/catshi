use std::collections::HashMap;

use anyhow::anyhow;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use common::store::{
    cf_archive::{CfArchiveGameSummary, CfArchiveStore, QuestionResult},
    user::{DbUser, UserStore},
};
use serde::Serialize;

use crate::{
    auth::CurrentUser,
    error::{AppError, HandlerResult},
    state::AppState,
};

#[derive(Debug, Clone, Serialize)]
pub struct GameSummaryResponse {
    game_number: i32,
    unique_players: i64,
    avg_score: f64,
    median_score: f64,
    max_score: f64,
    has_group: bool,
    played_by_user: bool,
}

impl From<CfArchiveGameSummary> for GameSummaryResponse {
    fn from(value: CfArchiveGameSummary) -> Self {
        Self {
            game_number: value.game_number,
            unique_players: value.unique_players,
            avg_score: value.avg_score,
            median_score: value.median_score,
            max_score: value.max_score,
            has_group: value.has_group,
            played_by_user: value.played_by_user,
        }
    }
}

pub async fn list_game_summaries(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> HandlerResult<Json<Vec<GameSummaryResponse>>> {
    let mut conn = state.db.conn().await?;

    let summaries = state
        .cf_archive_store
        .list_game_summaries(&mut conn, user.id)
        .await?;

    Ok(Json(summaries.into_iter().map(Into::into).collect()))
}

#[derive(Debug, Clone, Serialize)]
pub struct ArchiveUser {
    id: i32,
    discord_id: String,
    name: String,
}

impl From<DbUser> for ArchiveUser {
    fn from(value: DbUser) -> Self {
        Self {
            id: value.id,
            discord_id: value.discord_id,
            name: value.name,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct GameEntryResponse {
    message_url: String,
    user: ArchiveUser,
    results: [QuestionResult; 10],
    grouped: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct GameDetailsResponse {
    game_number: i32,
    entries: Vec<GameEntryResponse>,
}

pub async fn get_game(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(game_number): Path<i32>,
) -> HandlerResult<Json<GameDetailsResponse>> {
    let mut conn = state.db.conn().await?;

    let entries = state
        .cf_archive_store
        .get_by_game_number(&mut conn, game_number)
        .await?;

    if entries.is_empty() {
        return Err(AppError::with_status_code(
            anyhow!("game not found"),
            StatusCode::NOT_FOUND,
        ));
    }

    let user_ids: Vec<i32> = entries.iter().map(|e| e.user_id).collect();
    let users: HashMap<i32, ArchiveUser> = state
        .user_store
        .get_by_ids(&mut conn, &user_ids)
        .await?
        .into_iter()
        .map(|u| (u.id, u.into()))
        .collect();

    let entries = entries
        .into_iter()
        .map(|e| {
            let user = users
                .get(&e.user_id)
                .cloned()
                .ok_or_else(|| anyhow!("no user found for id {}", e.user_id))?;

            Ok(GameEntryResponse {
                message_url: format!(
                    "https://discord.com/channels/{}/{}/{}",
                    state.guild_id, state.cf_archive_channel_id, e.message_id
                ),
                user,
                results: e.results,
                grouped: e.grouped,
            })
        })
        .collect::<anyhow::Result<_>>()?;

    Ok(Json(GameDetailsResponse {
        game_number,
        entries,
    }))
}
