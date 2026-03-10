use crate::models::vendor::Vendor;
use sqlx::PgPool;

pub async fn list_vendors(db: Option<&PgPool>) -> anyhow::Result<Vec<Vendor>> {
    if let Some(pool) = db {
        let rows = sqlx::query_as::<_, Vendor>("SELECT id, name, contact, company_id FROM vendors ORDER BY id DESC LIMIT 100")
            .fetch_all(pool)
            .await?;
        Ok(rows)
    } else {
        Ok(vec![])
    }
}

pub async fn get_vendor(db: Option<&PgPool>, id: i64) -> anyhow::Result<Option<Vendor>> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Vendor>("SELECT id, name, contact, company_id FROM vendors WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        Ok(row)
    } else { Ok(None) }
}

pub async fn create_vendor(db: Option<&PgPool>, name: &str, contact: Option<&str>, company_id: Option<i64>) -> anyhow::Result<Vendor> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Vendor>("INSERT INTO vendors (name, contact, company_id) VALUES ($1,$2,$3) RETURNING id, name, contact, company_id")
            .bind(name)
            .bind(contact)
            .bind(company_id)
            .fetch_one(pool)
            .await?;
        Ok(row)
    } else { anyhow::bail!("no db") }
}

pub async fn update_vendor(db: Option<&PgPool>, id: i64, name: &str, contact: Option<&str>, company_id: Option<i64>) -> anyhow::Result<Vendor> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Vendor>("UPDATE vendors SET name=$1, contact=$2, company_id=$3 WHERE id=$4 RETURNING id, name, contact, company_id")
            .bind(name)
            .bind(contact)
            .bind(company_id)
            .bind(id)
            .fetch_one(pool)
            .await?;
        Ok(row)
    } else { anyhow::bail!("no db") }
}

pub async fn delete_vendor(db: Option<&PgPool>, id: i64) -> anyhow::Result<bool> {
    if let Some(pool) = db {
        let res = sqlx::query!("DELETE FROM vendors WHERE id = $1", id)
            .execute(pool)
            .await?;
        Ok(res.rows_affected() > 0)
    } else { Ok(false) }
}
