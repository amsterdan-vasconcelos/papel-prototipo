#[path = "accounts.rs"]
mod accounts;
#[path = "verification.rs"]
mod verification;

pub(super) use accounts::{login_record, register, verification_target};
pub(super) use verification::{save_verification, verify_email};
