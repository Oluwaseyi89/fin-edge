use crate::models::expense::Expense;
use sqlx::PgPool;

pub async fn list_expenses(db: Option<&PgPool>) -> anyhow::Result<Vec<Expense>> {
    if let Some(pool) = db {
        let rows = sqlx::query_as::<_, Expense>("SELECT id, description, amount, date, category, vendor_id, company_id FROM expenses ORDER BY id DESC LIMIT 100")
            .fetch_all(pool)
            .await?;
        Ok(rows)
    } else {
        Ok(vec![])
    }
}

pub async fn get_expense(db: Option<&PgPool>, id: i64) -> anyhow::Result<Option<Expense>> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Expense>("SELECT id, description, amount, date, category, vendor_id, company_id FROM expenses WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        Ok(row)
    } else {
        Ok(None)
    }
}

pub async fn create_expense(db: Option<&PgPool>, description: &str, amount: f64, date: Option<&str>, category: Option<&str>, vendor_id: Option<i64>, company_id: Option<i64>) -> anyhow::Result<Expense> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Expense>("INSERT INTO expenses (description, amount, date, category, vendor_id, company_id) VALUES ($1,$2,$3,$4,$5,$6) RETURNING id, description, amount, date, category, vendor_id, company_id")
            .bind(description)
            .bind(amount)
            .bind(date)
            .bind(category)
            .bind(vendor_id)
            .bind(company_id)
            .fetch_one(pool)
            .await?;
        Ok(row)
    } else {
        anyhow::bail!("no db")
    }
}

pub async fn update_expense(db: Option<&PgPool>, id: i64, description: &str, amount: f64, date: Option<&str>, category: Option<&str>, vendor_id: Option<i64>, company_id: Option<i64>) -> anyhow::Result<Expense> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Expense>("UPDATE expenses SET description=$1, amount=$2, date=$3, category=$4, vendor_id=$5, company_id=$6 WHERE id=$7 RETURNING id, description, amount, date, category, vendor_id, company_id")
            .bind(description)
            .bind(amount)
            .bind(date)
            .bind(category)
            .bind(vendor_id)
            .bind(company_id)
            .bind(id)
            .fetch_one(pool)
            .await?;
        Ok(row)
    } else {
        anyhow::bail!("no db")
    }
}

pub async fn delete_expense(db: Option<&PgPool>, id: i64) -> anyhow::Result<bool> {
    if let Some(pool) = db {
        let res = sqlx::query!("DELETE FROM expenses WHERE id = $1", id)
            .execute(pool)
            .await?;
        Ok(res.rows_affected() > 0)
    } else {
        Ok(false)
    }
}
