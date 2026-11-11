use super::{
    helpers::{digest, now, valid_email},
    signup::verify_password,
};
use crate::features::auth::{app::interfaces::AuthRepository, domain::User};
use anyhow::{Result, anyhow};
use uuid::Uuid;

pub async fn login(
    repo: &dyn AuthRepository,
    email: String,
    password: String,
) -> Result<(User, String, i64)> {
    let email = valid_email(email)?;
    let (user, hash) = repo
        .login_record(&email)
        .await?
        .ok_or_else(|| anyhow!("email ou senha inválidos"))?;
    if !user.email_verified {
        return Err(anyhow!("confirme seu email antes de entrar"));
    }
    verify_password(&hash, &password)?;
    let token = format!("{}.{}", Uuid::new_v4(), Uuid::new_v4());
    let expires = now()? + 60 * 60 * 24 * 30;
    repo.create_session(
        &Uuid::new_v4().to_string(),
        &user.id,
        &digest(&token),
        expires,
    )
    .await?;
    Ok((user, token, expires))
}
pub async fn current_user(repo: &dyn AuthRepository, token: &str) -> Result<Option<User>> {
    repo.session_user(&digest(token), now()?).await
}
pub async fn logout(repo: &dyn AuthRepository, token: &str) -> Result<()> {
    repo.revoke_session(&digest(token), now()?).await
}
