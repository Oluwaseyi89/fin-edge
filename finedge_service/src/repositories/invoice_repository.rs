use crate::models::invoice::Invoice;
use sqlx::PgPool;

pub async fn list_invoices(db: Option<&PgPool>) -> anyhow::Result<Vec<Invoice>> {
    if let Some(pool) = db {
        let rows = sqlx::query_as::<_, Invoice>("SELECT id, vendor_id, amount, due_date, status, company_id FROM invoices ORDER BY id DESC LIMIT 100")
            .fetch_all(pool)
            .await?;
        Ok(rows)
    } else {
        Ok(vec![])
    }
}

pub async fn get_invoice(db: Option<&PgPool>, id: i64) -> anyhow::Result<Option<Invoice>> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Invoice>("SELECT id, vendor_id, amount, due_date, status, company_id FROM invoices WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        Ok(row)
    } else { Ok(None) }
}

pub async fn create_invoice(db: Option<&PgPool>, vendor_id: Option<i64>, amount: f64, due_date: Option<&str>, status: Option<&str>, company_id: Option<i64>) -> anyhow::Result<Invoice> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Invoice>("INSERT INTO invoices (vendor_id, amount, due_date, status, company_id) VALUES ($1,$2,$3,$4,$5) RETURNING id, vendor_id, amount, due_date, status, company_id")
            .bind(vendor_id)
            .bind(amount)
            .bind(due_date)
            .bind(status)
            .bind(company_id)
            .fetch_one(pool)
            .await?;
        Ok(row)
    } else { anyhow::bail!("no db") }
}

pub async fn update_invoice(db: Option<&PgPool>, id: i64, vendor_id: Option<i64>, amount: f64, due_date: Option<&str>, status: Option<&str>, company_id: Option<i64>) -> anyhow::Result<Invoice> {
    if let Some(pool) = db {
        let row = sqlx::query_as::<_, Invoice>("UPDATE invoices SET vendor_id=$1, amount=$2, due_date=$3, status=$4, company_id=$5 WHERE id=$6 RETURNING id, vendor_id, amount, due_date, status, company_id")
            .bind(vendor_id)
            .bind(amount)
            .bind(due_date)
            .bind(status)
            .bind(company_id)
            .bind(id)
            .fetch_one(pool)
            .await?;
        Ok(row)
    } else { anyhow::bail!("no db") }
}

pub async fn delete_invoice(db: Option<&PgPool>, id: i64) -> anyhow::Result<bool> {
    if let Some(pool) = db {
        let res = sqlx::query!("DELETE FROM invoices WHERE id = $1", id)
            .execute(pool)
            .await?;
        Ok(res.rows_affected() > 0)
    } else { Ok(false) }
}
