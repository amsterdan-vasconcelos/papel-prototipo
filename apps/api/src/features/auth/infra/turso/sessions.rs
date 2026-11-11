use crate::features::{auth::domain::User, table::infra::TursoTableRepository};
use anyhow::Result;

pub(super) async fn create(
    repo: &TursoTableRepository,
    id: &str,
    user: &str,
    hash: &str,
    expires: i64,
) -> Result<()> {
    repo.database.connect()?.execute("INSERT INTO sessions(id,user_id,token_hash,expires_at,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?5)",(id,user,hash,expires,now())).await?;
    Ok(())
}
pub(super) async fn find_user(
    repo: &TursoTableRepository,
    hash: &str,
    now: i64,
) -> Result<Option<User>> {
    let c = repo.database.connect()?;
    let mut rows=c.query("SELECT u.id,u.name,u.email,u.email_verified FROM sessions s JOIN users u ON u.id=s.user_id WHERE s.token_hash=?1 AND s.expires_at>?2 AND s.revoked_at IS NULL",(hash,now)).await?;
    let Some(r) = rows.next().await? else {
        return Ok(None);
    };
    Ok(Some(User {
        id: r.get(0)?,
        name: r.get(1)?,
        email: r.get(2)?,
        email_verified: r.get::<i64>(3)? != 0,
    }))
}
pub(super) async fn revoke(repo: &TursoTableRepository, hash: &str, now: i64) -> Result<()> {
    repo.database
        .connect()?
        .execute(
            "UPDATE sessions SET revoked_at=?1,updated_at=?1 WHERE token_hash=?2",
            (now, hash),
        )
        .await?;
    Ok(())
}
fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}
