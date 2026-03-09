use sqlx::PgPool;
use crate::models::user::User;
use sqlx::Row;

pub async fn find_by_email(pool: Option<&PgPool>, email: &str) -> Option<User> {
    // If we have a pool, query the database (adjust columns as needed)
    if let Some(p) = pool {
        if let Ok(row) = sqlx::query("SELECT id, email, name, company, role, password_hash FROM users WHERE email = $1 LIMIT 1")
            .bind(email)
            .fetch_one(p)
            .await
        {
            let id: i64 = row.try_get("id").ok()?;
            let email: String = row.try_get("email").ok()?;
            let name: String = row.try_get("name").ok()?;
            let company: Option<String> = row.try_get("company").ok();
            let role: String = row.try_get("role").ok()?;
            let password_hash: Option<String> = row.try_get("password_hash").ok();

            return Some(User {
                id: id.to_string(),
                email,
                name,
                company,
                role,
                password_hash,
            })
        }
        return None
    }

    // Mock fallback: return demo user for demo email
    if email == "demo@finedge.com" {
        return Some(User { id: "1".to_string(), email: email.to_string(), name: "John Doe".to_string(), company: Some("FinEdge Demo Corp".to_string()), role: "admin".to_string(), password_hash: None })
    }

    None
}

pub async fn create_user(pool: Option<&PgPool>, email: &str, name: &str, password_hash: &str) -> Option<User> {
    if let Some(p) = pool {
        if let Ok(row) = sqlx::query("INSERT INTO users (email, name, password_hash, company, role) VALUES ($1, $2, $3, $4, $5) RETURNING id, email, name, company, role")
            .bind(email)
            .bind(name)
            .bind(password_hash)
            .bind::<Option<&str>>(None)
            .bind("user")
            .fetch_one(p)
            .await
        {
            let id: i64 = row.try_get("id").ok()?;
            let email: String = row.try_get("email").ok()?;
            let name: String = row.try_get("name").ok()?;
            let company: Option<String> = row.try_get("company").ok();
            let role: String = row.try_get("role").ok()?;

            return Some(User {
                id: id.to_string(),
                email,
                name,
                company,
                role,
                password_hash: Some(password_hash.to_string()),
            })
        }
    }

    None
}
