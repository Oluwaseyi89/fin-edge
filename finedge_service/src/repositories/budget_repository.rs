use crate::models::budget::Budget;
use sqlx::PgPool;

pub async fn list_budgets(db: Option<&PgPool>) -> anyhow::Result<Vec<Budget>> {
    if let Some(pool) = db {
        let rows = sqlx::query_as::<_, Budget>("SELECT id, name, amount, start_date, end_date, company_id FROM budgets ORDER BY id DESC LIMIT 100")
            .fetch_all(pool)
            .await?;
        Ok(rows)
    } else {
        Ok(vec![])
    }
}

pub async fn get_budget(db: Option<&PgPool>, id: i64) -> anyhow::Result<Option<Budget>> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Budget>("SELECT id, name, amount, start_date, end_date, company_id FROM budgets WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        Ok(row)
    } else {
        Ok(None)
    }
}

pub async fn create_budget(db: Option<&PgPool>, name: &str, amount: f64, start_date: Option<&str>, end_date: Option<&str>, company_id: Option<i64>) -> anyhow::Result<Budget> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Budget>("INSERT INTO budgets (name, amount, start_date, end_date, company_id) VALUES ($1,$2,$3,$4,$5) RETURNING id, name, amount, start_date, end_date, company_id")
            .bind(name)
            .bind(amount)
            .bind(start_date)
            .bind(end_date)
            .bind(company_id)
            .fetch_one(pool)
            .await?;
        Ok(row)
    } else {
        anyhow::bail!("no db")
    }
}

pub async fn update_budget(db: Option<&PgPool>, id: i64, name: &str, amount: f64, start_date: Option<&str>, end_date: Option<&str>, company_id: Option<i64>) -> anyhow::Result<Budget> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Budget>("UPDATE budgets SET name=$1, amount=$2, start_date=$3, end_date=$4, company_id=$5 WHERE id=$6 RETURNING id, name, amount, start_date, end_date, company_id")
            .bind(name)
            .bind(amount)
            .bind(start_date)
            .bind(end_date)
            .bind(company_id)
            .bind(id)
            .fetch_one(pool)
            .await?;
        Ok(row)
    } else {
        anyhow::bail!("no db")
    }
}

pub async fn delete_budget(db: Option<&PgPool>, id: i64) -> anyhow::Result<bool> {
    if let Some(pool) = db {
        let res = sqlx::query!("DELETE FROM budgets WHERE id = $1", id)
            .execute(pool)
            .await?;
        Ok(res.rows_affected() > 0)
    } else {
        Ok(false)
    }
}
