use anyhow::Result;
use turso::Database;

pub(super) async fn initialize(database: &Database) -> Result<()> {
    let connection = database.connect()?;
    for statement in [
        "CREATE TABLE IF NOT EXISTS users (id TEXT PRIMARY KEY, name TEXT NOT NULL, email TEXT NOT NULL UNIQUE, email_verified INTEGER NOT NULL DEFAULT 0, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL)",
        "CREATE TABLE IF NOT EXISTS auth_accounts (id TEXT PRIMARY KEY, user_id TEXT NOT NULL, provider_id TEXT NOT NULL, provider_account_id TEXT NOT NULL, password_hash TEXT, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL, UNIQUE(provider_id, provider_account_id))",
        "CREATE TABLE IF NOT EXISTS sessions (id TEXT PRIMARY KEY, user_id TEXT NOT NULL, token_hash TEXT NOT NULL UNIQUE, expires_at INTEGER NOT NULL, revoked_at INTEGER, ip_address TEXT, user_agent TEXT, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL)",
        "CREATE TABLE IF NOT EXISTS verifications (id TEXT PRIMARY KEY, identifier TEXT NOT NULL, purpose TEXT NOT NULL, value_hash TEXT NOT NULL UNIQUE, expires_at INTEGER NOT NULL, consumed_at INTEGER, created_at INTEGER NOT NULL)",
        "CREATE TABLE IF NOT EXISTS workspace_members (workspace_id INTEGER NOT NULL, user_id TEXT NOT NULL, role TEXT NOT NULL CHECK(role IN ('owner','editor','viewer')), joined_at INTEGER NOT NULL, PRIMARY KEY(workspace_id,user_id))",
        "CREATE TABLE IF NOT EXISTS workspace_invitations (id TEXT PRIMARY KEY, workspace_id INTEGER NOT NULL, invited_by_user_id TEXT NOT NULL, invited_user_id TEXT NOT NULL, role TEXT NOT NULL DEFAULT 'viewer' CHECK(role='viewer'), status TEXT NOT NULL DEFAULT 'pending' CHECK(status IN ('pending','accepted','declined','revoked','expired')), created_at INTEGER NOT NULL, expires_at INTEGER NOT NULL, responded_at INTEGER)",
        "CREATE INDEX IF NOT EXISTS idx_sessions_user ON sessions(user_id,expires_at)",
        "CREATE INDEX IF NOT EXISTS idx_verifications_lookup ON verifications(identifier,purpose,expires_at)",
        "CREATE INDEX IF NOT EXISTS idx_workspace_invites_user ON workspace_invitations(invited_user_id,status,expires_at)",
        "CREATE TRIGGER IF NOT EXISTS unique_workspace_name_for_member_insert BEFORE INSERT ON workspace_members WHEN EXISTS(SELECT 1 FROM workspace_members current JOIN workspaces existing ON existing.id=current.workspace_id JOIN workspaces incoming ON incoming.id=NEW.workspace_id WHERE current.user_id=NEW.user_id AND current.workspace_id<>NEW.workspace_id AND lower(existing.name)=lower(incoming.name)) BEGIN SELECT RAISE(ABORT,'nome de workspace já usado pelo usuário'); END",
        "CREATE TRIGGER IF NOT EXISTS unique_workspace_name_for_member_update BEFORE UPDATE OF user_id,workspace_id ON workspace_members WHEN EXISTS(SELECT 1 FROM workspace_members current JOIN workspaces existing ON existing.id=current.workspace_id JOIN workspaces incoming ON incoming.id=NEW.workspace_id WHERE current.user_id=NEW.user_id AND current.workspace_id<>NEW.workspace_id AND lower(existing.name)=lower(incoming.name)) BEGIN SELECT RAISE(ABORT,'nome de workspace já usado pelo usuário'); END",
        "CREATE TRIGGER IF NOT EXISTS unique_workspace_name_update BEFORE UPDATE OF name ON workspaces WHEN EXISTS(SELECT 1 FROM workspace_members current JOIN workspace_members other ON other.user_id=current.user_id JOIN workspaces existing ON existing.id=other.workspace_id WHERE current.workspace_id=NEW.id AND other.workspace_id<>NEW.id AND lower(existing.name)=lower(NEW.name)) BEGIN SELECT RAISE(ABORT,'nome de workspace já usado pelo usuário'); END",
    ] {
        connection.execute(statement, ()).await?;
    }
    Ok(())
}
