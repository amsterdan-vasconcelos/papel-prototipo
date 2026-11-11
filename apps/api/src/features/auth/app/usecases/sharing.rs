use super::helpers::{now, valid_email};
use crate::features::auth::{
    app::interfaces::AuthRepository,
    domain::{Invitation, Member},
};
use anyhow::Result;

pub async fn create_invitation(
    repo: &dyn AuthRepository,
    workspace: i64,
    inviter: &str,
    email: String,
) -> Result<String> {
    repo.create_invitation(workspace, inviter, &valid_email(email)?, now()?)
        .await
}
pub async fn invitations(repo: &dyn AuthRepository, user: &str) -> Result<Vec<Invitation>> {
    repo.invitations(user, now()?).await
}
pub async fn respond_invitation(
    repo: &dyn AuthRepository,
    id: &str,
    user: &str,
    accept: bool,
) -> Result<()> {
    repo.respond_invitation(id, user, accept, now()?).await
}
pub async fn members(repo: &dyn AuthRepository, workspace: i64) -> Result<Vec<Member>> {
    repo.members(workspace).await
}
pub async fn change_role(
    repo: &dyn AuthRepository,
    workspace: i64,
    target: &str,
    role: &str,
) -> Result<()> {
    repo.change_role(workspace, target, role, now()?).await
}
pub async fn remove_member(repo: &dyn AuthRepository, workspace: i64, target: &str) -> Result<()> {
    repo.remove_member(workspace, target).await
}

pub async fn transfer_ownership(
    repo: &dyn AuthRepository,
    workspace: i64,
    owner: &str,
    target: &str,
) -> Result<()> {
    if owner == target {
        anyhow::bail!("selecione outro membro para transferir a propriedade");
    }
    repo.transfer_ownership(workspace, owner, target).await
}
