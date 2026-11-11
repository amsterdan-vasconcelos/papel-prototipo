use crate::features::{auth::domain::User, table::infra::TursoTableRepository};
use anyhow::{Result, anyhow};

pub async fn save_verification(
    repo: &TursoTableRepository,
    email: &str,
    hash: &str,
    expires: i64,
) -> Result<()> {
    repo.database.connect()?.execute("INSERT INTO verifications(id,identifier,purpose,value_hash,expires_at,created_at) VALUES(?1,?2,'email_verification',?3,?4,?5)",(uuid::Uuid::new_v4().to_string(),email,hash,expires,now())).await?;
    Ok(())
}
pub async fn verify_email(repo: &TursoTableRepository, hash: &str, now: i64) -> Result<User> {
    let c = repo.database.connect()?;
    let mut rows=c.query("SELECT identifier FROM verifications WHERE value_hash=?1 AND purpose='email_verification' AND consumed_at IS NULL AND expires_at>?2",(hash,now)).await?;
    let email: String = rows
        .next()
        .await?
        .ok_or_else(|| anyhow!("link inválido ou expirado"))?
        .get(0)?;
    drop(rows);
    c.execute(
        "UPDATE users SET email_verified=1,updated_at=?1 WHERE email=?2",
        (now, email.as_str()),
    )
    .await?;
    c.execute(
        "UPDATE verifications SET consumed_at=?1 WHERE value_hash=?2",
        (now, hash),
    )
    .await?;
    let mut rows = c
        .query(
            "SELECT id,name,email,email_verified FROM users WHERE email=?1",
            (email.as_str(),),
        )
        .await?;
    let row = rows
        .next()
        .await?
        .ok_or_else(|| anyhow!("usuário não encontrado"))?;
    let user = User {
        id: row.get(0)?,
        name: row.get(1)?,
        email: row.get(2)?,
        email_verified: row.get::<i64>(3)? != 0,
    };
    drop(rows);
    let mut count = c
        .query("SELECT COUNT(*) FROM users WHERE email_verified=1", ())
        .await?;
    if count.next().await?.unwrap().get::<i64>(0)? == 1 {
        c.execute("INSERT OR IGNORE INTO workspace_members(workspace_id,user_id,role,joined_at) SELECT id,?1,'owner',?2 FROM workspaces",(user.id.as_str(),now)).await?;
    }
    Ok(user)
}
fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}
