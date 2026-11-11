use crate::features::table::app::error::{ApplicationError, Result};

pub(super) fn valid_name(name: String) -> Result<String> {
    let name = name.trim().to_owned();
    if name.is_empty() || name.chars().count() > 64 || api_contract::slugify(&name).is_empty() {
        return Err(ApplicationError::Validation(
            "nome deve ter entre 1 e 64 caracteres e conter letras ou números".to_owned(),
        ));
    }
    Ok(name)
}
