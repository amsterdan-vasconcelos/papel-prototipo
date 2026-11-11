use crate::features::{
    editing::app::interfaces::EditingRepository, table::infra::TursoTableRepository,
};
use anyhow::Result;
use api_contract::{EditingLease, EditingState, EditingUser};

#[async_trait::async_trait]
impl EditingRepository for TursoTableRepository {
    async fn user_leases(&self, workspace: i64, user: &str, now: i64) -> Result<Vec<EditingLease>> {
        let connection = self.database.connect()?;
        let mut rows = connection.query("SELECT l.kind,l.resource_id,l.expires_at FROM resource_edit_locks l WHERE l.user_id=?1 AND l.expires_at>?2 AND ((l.kind='table' AND EXISTS (SELECT 1 FROM workspace_tables t WHERE t.id=l.resource_id AND t.workspace_id=?3)) OR (l.kind='document' AND EXISTS (SELECT 1 FROM workspace_documents d WHERE d.id=l.resource_id AND d.workspace_id=?3)))", (user,now,workspace)).await?;
        let mut result = Vec::new();
        while let Some(row) = rows.next().await? {
            result.push(EditingLease {
                kind: row.get(0)?,
                resource_id: row.get(1)?,
                expires_at: row.get(2)?,
            });
        }
        Ok(result)
    }
    async fn state(&self, kind: &str, id: i64, viewer: &str, now: i64) -> Result<EditingState> {
        let c = self.database.connect()?;
        c.execute(
            "DELETE FROM resource_edit_locks WHERE expires_at<=?1",
            (now,),
        )
        .await?;
        let mut q = c.query("SELECT u.id,u.name,u.email,l.started_at,l.expires_at FROM resource_edit_locks l JOIN users u ON u.id=l.user_id WHERE l.kind=?1 AND l.resource_id=?2", (kind,id)).await?;
        let Some(row) = q.next().await? else {
            return Ok(empty_state());
        };
        let id = row.get::<String>(0)?;
        Ok(EditingState {
            editor: Some(EditingUser {
                id: id.clone(),
                name: row.get(1)?,
                email: row.get(2)?,
            }),
            started_at: Some(row.get(3)?),
            expires_at: Some(row.get(4)?),
            is_current_user_editing: id == viewer,
        })
    }
    async fn acquire(
        &self,
        kind: &str,
        id: i64,
        user: &str,
        now: i64,
        expires: i64,
    ) -> Result<bool> {
        let c = self.database.connect()?;
        c.execute("INSERT INTO resource_edit_locks(kind,resource_id,user_id,started_at,expires_at) VALUES(?1,?2,?3,?4,?5) ON CONFLICT(kind,resource_id) DO UPDATE SET user_id=excluded.user_id,started_at=excluded.started_at,expires_at=excluded.expires_at WHERE resource_edit_locks.expires_at<=?4 OR resource_edit_locks.user_id=?3", (kind,id,user,now,expires)).await?;
        let mut q = c.query("SELECT user_id FROM resource_edit_locks WHERE kind=?1 AND resource_id=?2 AND expires_at>?3", (kind,id,now)).await?;
        Ok(q.next()
            .await?
            .is_some_and(|row| row.get::<String>(0).is_ok_and(|owner| owner == user)))
    }
    async fn release(&self, kind: &str, id: i64, user: &str) -> Result<()> {
        self.database
            .connect()?
            .execute(
                "DELETE FROM resource_edit_locks WHERE kind=?1 AND resource_id=?2 AND user_id=?3",
                (kind, id, user),
            )
            .await?;
        Ok(())
    }
    async fn interrupt(&self, kind: &str, id: i64) -> Result<()> {
        self.database
            .connect()?
            .execute(
                "DELETE FROM resource_edit_locks WHERE kind=?1 AND resource_id=?2",
                (kind, id),
            )
            .await?;
        Ok(())
    }
}

fn empty_state() -> EditingState {
    EditingState {
        editor: None,
        started_at: None,
        expires_at: None,
        is_current_user_editing: false,
    }
}
