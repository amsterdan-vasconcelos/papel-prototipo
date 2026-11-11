#[derive(Clone, Debug)]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    pub email_verified: bool,
}

impl From<User> for api_contract::User {
    fn from(value: User) -> Self {
        Self {
            id: value.id,
            name: value.name,
            email: value.email,
            email_verified: value.email_verified,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Invitation {
    pub id: String,
    pub workspace_id: i64,
    pub workspace_name: String,
    pub invited_by: User,
    pub role: String,
    pub status: String,
    pub expires_at: i64,
}

impl From<Invitation> for api_contract::Invitation {
    fn from(value: Invitation) -> Self {
        Self {
            id: value.id,
            workspace_id: value.workspace_id,
            workspace_name: value.workspace_name,
            invited_by: value.invited_by.into(),
            role: value.role,
            status: value.status,
            expires_at: value.expires_at,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Member {
    pub user: User,
    pub role: String,
}

impl From<Member> for api_contract::WorkspaceMember {
    fn from(value: Member) -> Self {
        Self {
            user: value.user.into(),
            role: value.role,
        }
    }
}
