use crate::features::{auth::domain::User, table::infra::TursoTableRepository};
use anyhow::Result;

pub async fn register(repo: &TursoTableRepository, user: &User, hash: &str) -> Result<()> {
    let c = repo.database.connect()?;
    let now = now();
    c.execute("INSERT INTO users(id,name,email,email_verified,created_at,updated_at) VALUES(?1,?2,?3,0,?4,?4)",(user.id.as_str(),user.name.as_str(),user.email.as_str(),now)).await?;
    c.execute("INSERT INTO auth_accounts(id,user_id,provider_id,provider_account_id,password_hash,created_at,updated_at) VALUES(?1,?2,'credential',?3,?4,?5,?5)",(uuid::Uuid::new_v4().to_string(),user.id.as_str(),user.id.as_str(),hash,now)).await?;
    Ok(())
}
pub async fn login_record(
    repo: &TursoTableRepository,
    email: &str,
) -> Result<Option<(User, String)>> {
    let c = repo.database.connect()?;
    let mut rows=c.query("SELECT u.id,u.name,u.email,u.email_verified,a.password_hash FROM users u JOIN auth_accounts a ON a.user_id=u.id WHERE u.email=?1 AND a.provider_id='credential'",(email,)).await?;
    let Some(row) = rows.next().await? else {
        return Ok(None);
    };
    Ok(Some((
        User {
            id: row.get(0)?,
            name: row.get(1)?,
            email: row.get(2)?,
            email_verified: row.get::<i64>(3)? != 0,
        },
        row.get(4)?,
    )))
}
pub async fn verification_target(
    repo: &TursoTableRepository,
    email: &str,
) -> Result<Option<(User, bool)>> {
    let c = repo.database.connect()?;
    let mut rows = c
        .query(
            "SELECT id,name,email,email_verified FROM users WHERE email=?1",
            (email,),
        )
        .await?;
    let Some(row) = rows.next().await? else {
        return Ok(None);
    };
    let verified = row.get::<i64>(3)? != 0;
    let user = User {
        id: row.get(0)?,
        name: row.get(1)?,
        email: row.get(2)?,
        email_verified: verified,
    };
    Ok(Some((user, verified)))
}
fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}
