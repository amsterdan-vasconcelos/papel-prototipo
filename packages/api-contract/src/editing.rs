use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EditingUser {
    pub id: String,
    pub name: String,
    pub email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EditingState {
    pub editor: Option<EditingUser>,
    pub started_at: Option<i64>,
    pub expires_at: Option<i64>,
    pub is_current_user_editing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EditingLease {
    pub kind: String,
    pub resource_id: i64,
    pub expires_at: i64,
}
