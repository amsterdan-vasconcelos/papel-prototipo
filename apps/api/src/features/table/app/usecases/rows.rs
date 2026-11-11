use std::collections::HashMap;

use crate::features::table::app::{
    error::{ApplicationError, Result},
    interfaces::TableRepository,
};

pub async fn create_row(
    repository: &dyn TableRepository,
    table_id: i64,
    position: i64,
) -> Result<i64> {
    Ok(repository.insert_row(table_id, position).await?)
}

pub async fn delete_row(repository: &dyn TableRepository, table_id: i64, id: i64) -> Result<()> {
    let table = repository.load_table(table_id).await?;
    if !table.rows.iter().any(|row| row.id == id) {
        return Err(ApplicationError::NotFound(
            "a linha solicitada não existe".to_owned(),
        ));
    }
    Ok(repository.delete_row(table_id, id).await?)
}

pub async fn update_cell(
    repository: &dyn TableRepository,
    table_id: i64,
    row_id: i64,
    column_id: i64,
    value: String,
) -> Result<()> {
    let table = repository.load_table(table_id).await?;
    if !table.rows.iter().any(|row| row.id == row_id) {
        return Err(ApplicationError::NotFound(
            "a linha solicitada não existe".to_owned(),
        ));
    }
    let column = table
        .columns
        .iter()
        .find(|column| column.id == column_id)
        .ok_or_else(|| ApplicationError::NotFound("a coluna solicitada não existe".to_owned()))?;
    let value = column.kind.validate_value(&value).map_err(|error| {
        ApplicationError::Validation(format!("coluna {}: {error}", column.name))
    })?;
    Ok(repository
        .save_row(table_id, row_id, HashMap::from([(column_id, value)]))
        .await?)
}
