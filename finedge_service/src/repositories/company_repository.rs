use crate::models::company::Company;
use sqlx::PgPool;

pub async fn list_companies(db: Option<&PgPool>) -> anyhow::Result<Vec<Company>> {
    if let Some(pool) = db {
        let rows = sqlx::query_as::<_, Company>("SELECT id, name, address FROM companies ORDER BY id DESC LIMIT 100")
            .fetch_all(pool)
            .await?;
        Ok(rows)
    } else {
        Ok(vec![])
    }
}

pub async fn get_company(db: Option<&PgPool>, id: i64) -> anyhow::Result<Option<Company>> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Company>("SELECT id, name, address FROM companies WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        Ok(row)
    } else { Ok(None) }
}

pub async fn create_company(db: Option<&PgPool>, name: &str, address: Option<&str>) -> anyhow::Result<Company> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Company>("INSERT INTO companies (name, address) VALUES ($1,$2) RETURNING id, name, address")
            .bind(name)
            .bind(address)
            .fetch_one(pool)
            .await?;
        Ok(row)
    } else { anyhow::bail!("no db") }
}

pub async fn update_company(db: Option<&PgPool>, id: i64, name: &str, address: Option<&str>) -> anyhow::Result<Company> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Company>("UPDATE companies SET name=$1, address=$2 WHERE id=$3 RETURNING id, name, address")
            .bind(name)
            .bind(address)
            .bind(id)
            .fetch_one(pool)
            .await?;
        Ok(row)
    } else { anyhow::bail!("no db") }
}

pub async fn delete_company(db: Option<&PgPool>, id: i64) -> anyhow::Result<bool> {
    if let Some(pool) = db {
        let res = sqlx::query!("DELETE FROM companies WHERE id = $1", id)
            .execute(pool)
            .await?;
        Ok(res.rows_affected() > 0)
    } else { Ok(false) }
}
