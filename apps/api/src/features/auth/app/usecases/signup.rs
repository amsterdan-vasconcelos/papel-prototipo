use super::helpers::{digest, now, valid_email};
use crate::features::auth::{
    app::interfaces::{AuthRepository, VerificationEmail},
    domain::User,
};
use anyhow::{Result, anyhow};
use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};
use uuid::Uuid;

pub async fn register(
    repo: &dyn AuthRepository,
    mail: &dyn VerificationEmail,
    name: String,
    email: String,
    password: String,
) -> Result<()> {
    let name = name.trim().to_owned();
    if name.is_empty() || name.chars().count() > 80 {
        return Err(anyhow!("nome deve ter entre 1 e 80 caracteres"));
    }
    let email = valid_email(email)?;
    if password.chars().count() < 10 {
        return Err(anyhow!("a senha deve ter pelo menos 10 caracteres"));
    }
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| anyhow!(e.to_string()))?
        .to_string();
    let user = User {
        id: Uuid::new_v4().to_string(),
        name,
        email: email.clone(),
        email_verified: false,
    };
    repo.register(&user, &hash).await?;
    let token = Uuid::new_v4().to_string();
    repo.save_verification(&email, &digest(&token), now()? + 86400)
        .await?;
    mail.send(&email, &user.name, &token).await
}

pub async fn verify(repo: &dyn AuthRepository, token: String) -> Result<User> {
    repo.verify_email(&digest(&token), now()?).await
}

pub async fn resend_verification(
    repo: &dyn AuthRepository,
    mail: &dyn VerificationEmail,
    email: String,
) -> Result<()> {
    let email = valid_email(email)?;
    if let Some((user, verified)) = repo.verification_target(&email).await? {
        if !verified {
            let token = Uuid::new_v4().to_string();
            repo.save_verification(&email, &digest(&token), now()? + 86400)
                .await?;
            mail.send(&email, &user.name, &token).await?;
        }
    }
    Ok(())
}

pub(super) fn verify_password(hash: &str, password: &str) -> Result<()> {
    let parsed = PasswordHash::new(hash).map_err(|e| anyhow!(e.to_string()))?;
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .map_err(|_| anyhow!("email ou senha inválidos"))
}
