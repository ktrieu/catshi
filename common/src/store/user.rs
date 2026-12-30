use anyhow::{anyhow, bail};
use serenity::all::UserId;
use sqlx::{query, query_as};
use trait_variant::make;

use crate::{currency::Currency, store::DbExecutor};

#[derive(Debug, sqlx::FromRow, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub struct DbUser {
    pub id: i32,
    pub discord_id: String,
    pub name: String,
    pub cash_balance: Currency,
}

pub struct CreateDbUser {
    pub name: String,
    pub discord_id: String,
    pub initial_balance: Currency,
}

#[make(Send)]
pub trait UserStore {
    async fn create_if_not_exists(
        &self,
        db: &mut impl DbExecutor,
        c: CreateDbUser,
    ) -> anyhow::Result<DbUser>;
    async fn get_by_discord_id(
        &self,
        db: &mut impl DbExecutor,
        discord_id: &UserId,
    ) -> anyhow::Result<Option<DbUser>>;
    async fn get_by_discord_ids(
        &self,
        db: &mut impl DbExecutor,
        discord_ids: Vec<UserId>,
    ) -> anyhow::Result<Vec<DbUser>>;
    async fn get_by_id(&self, db: &mut impl DbExecutor, id: i32) -> anyhow::Result<DbUser>;
    async fn get_by_ids(
        &self,
        db: &mut impl DbExecutor,
        ids: &[i32],
    ) -> anyhow::Result<Vec<DbUser>>;
    async fn get_by_name(
        &self,
        db: &mut impl DbExecutor,
        name: &str,
    ) -> anyhow::Result<Vec<DbUser>>;
    async fn get_system_user(&self, db: &mut impl DbExecutor) -> anyhow::Result<DbUser>;
    async fn increment_balance_by_id(
        &self,
        db: &mut impl DbExecutor,
        id: i32,
        amount: Currency,
    ) -> anyhow::Result<()>;
}

#[derive(Debug, Clone)]
pub struct DbUserStore {}

impl UserStore for DbUserStore {
    async fn create_if_not_exists(
        &self,
        db: &mut impl DbExecutor,
        c: CreateDbUser,
    ) -> anyhow::Result<DbUser> {
        let user = query_as!(
            DbUser,
            r#"
            INSERT INTO users (
                discord_id,
                name,
                cash_balance
            )
            VALUES ($1, $2, $3) ON CONFLICT (discord_id) DO NOTHING
            RETURNING
                id,
                discord_id,
                name,
                cash_balance
            "#,
            c.discord_id,
            c.name,
            i64::from(c.initial_balance),
        )
        .fetch_one(db.psql())
        .await?;

        Ok(user)
    }

    async fn get_by_discord_id(
        &self,
        db: &mut impl DbExecutor,
        discord_id: &UserId,
    ) -> anyhow::Result<Option<DbUser>> {
        let discord_id = discord_id.to_string();

        let user = query_as!(
            DbUser,
            r#"
            SELECT
                id,
                name,
                discord_id,
                cash_balance
            FROM users
            WHERE
                discord_id = $1
            "#,
            discord_id,
        )
        .fetch_optional(db.psql())
        .await?;

        Ok(user)
    }

    async fn get_by_discord_ids(
        &self,
        db: &mut impl DbExecutor,
        discord_ids: Vec<UserId>,
    ) -> anyhow::Result<Vec<DbUser>> {
        let discord_ids: Vec<String> = discord_ids.iter().map(|id| id.to_string()).collect();

        let users = query_as!(
            DbUser,
            r#"
            SELECT
                id,
                name,
                discord_id,
                cash_balance
            FROM users
            WHERE
                discord_id = ANY($1)
            "#,
            &discord_ids,
        )
        .fetch_all(db.psql())
        .await?;

        Ok(users)
    }

    async fn get_by_id(&self, db: &mut impl DbExecutor, id: i32) -> anyhow::Result<DbUser> {
        let user = query_as!(
            DbUser,
            r#"
            SELECT
                id,
                name,
                discord_id,
                cash_balance
            FROM users
            WHERE
                id = $1
            "#,
            id,
        )
        .fetch_one(db.psql())
        .await?;

        Ok(user)
    }

    async fn get_by_ids(
        &self,
        db: &mut impl DbExecutor,
        ids: &[i32],
    ) -> anyhow::Result<Vec<DbUser>> {
        let users = query_as!(
            DbUser,
            r#"
            SELECT
                id,
                name,
                discord_id,
                cash_balance
            FROM users
            WHERE
                id = ANY($1)
            "#,
            ids,
        )
        .fetch_all(db.psql())
        .await?;

        Ok(users)
    }

    async fn get_by_name(
        &self,
        db: &mut impl DbExecutor,
        name: &str,
    ) -> anyhow::Result<Vec<DbUser>> {
        let users = query_as!(
            DbUser,
            r#"
            SELECT
                id,
                name,
                discord_id,
                cash_balance
            FROM users
            WHERE
                name = $1
            ORDER BY id ASC
            "#,
            name,
        )
        .fetch_all(db.psql())
        .await?;

        Ok(users)
    }

    async fn get_system_user(&self, db: &mut impl DbExecutor) -> anyhow::Result<DbUser> {
        self.get_by_discord_id(db, &UserId::new(0))
            .await?
            .ok_or(anyhow!("system user not found"))
    }

    async fn increment_balance_by_id(
        &self,
        db: &mut impl DbExecutor,
        id: i32,
        amount: Currency,
    ) -> anyhow::Result<()> {
        let result = query!(
            r#"UPDATE users SET cash_balance = cash_balance + $1 WHERE id = $2"#,
            i64::from(amount),
            id,
        )
        .execute(db.psql())
        .await?;

        if result.rows_affected() != 1 {
            bail!("no rows written for increment_balance_by_id")
        }

        Ok(())
    }
}
