use crate::models::notification::Notification;
use sqlx::PgPool;

pub async fn list_notifications(db: Option<&PgPool>) -> anyhow::Result<Vec<Notification>> {
    if let Some(pool) = db {
        let rows = sqlx::query_as::<_, Notification>("SELECT id, user_id, message, read, created_at FROM notifications ORDER BY id DESC LIMIT 100")
            .fetch_all(pool)
            .await?;
        Ok(rows)
    } else {
        Ok(vec![])
    }
}

pub async fn get_notification(db: Option<&PgPool>, id: i64) -> anyhow::Result<Option<Notification>> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Notification>("SELECT id, user_id, message, read, created_at FROM notifications WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        Ok(row)
    } else { Ok(None) }
}

pub async fn create_notification(db: Option<&PgPool>, user_id: Option<i64>, message: &str) -> anyhow::Result<Notification> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Notification>("INSERT INTO notifications (user_id, message) VALUES ($1,$2) RETURNING id, user_id, message, read, created_at")
            .bind(user_id)
            .bind(message)
            .fetch_one(pool)
            .await?;
        Ok(row)
    } else { anyhow::bail!("no db") }
}

pub async fn mark_read(db: Option<&PgPool>, id: i64, read: bool) -> anyhow::Result<Notification> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Notification>("UPDATE notifications SET read = $1 WHERE id = $2 RETURNING id, user_id, message, read, created_at")
            .bind(read)
            .bind(id)
            .fetch_one(pool)
            .await?;
        Ok(row)
    } else { anyhow::bail!("no db") }
}

pub async fn delete_notification(db: Option<&PgPool>, id: i64) -> anyhow::Result<bool> {
    if let Some(pool) = db {
        let res = sqlx::query!("DELETE FROM notifications WHERE id = $1", id)
            .execute(pool)
            .await?;
        Ok(res.rows_affected() > 0)
    } else { Ok(false) }
}
