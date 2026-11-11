use crate::features::table::{
    app::{
        error::{ApplicationError, Result},
        interfaces::TableRepository,
    },
    domain::{Column, ColumnKind},
};

pub async fn create_column(
    repository: &dyn TableRepository,
    table_id: i64,
    position: i64,
    name: String,
    kind: ColumnKind,
) -> Result<i64> {
    let column = Column::new(0, name, kind)
        .map_err(|error| ApplicationError::Validation(error.to_string()))?;
    let table = repository.load_table(table_id).await?;
    super::validation::validate_column_name(&table, None, &column.name)?;
    if matches!(&column.kind, ColumnKind::Formula { .. }) {
        super::validation::validate_formula_sources(&table, &column.kind, None)?;
    }
    repository
        .insert_column(table_id, position, &column.name, &column.kind)
        .await
        .map_err(map_column_write_error)
}

pub async fn delete_column(repository: &dyn TableRepository, table_id: i64, id: i64) -> Result<()> {
    let table = repository.load_table(table_id).await?;
    if !table.columns.iter().any(|column| column.id == id) {
        return Err(ApplicationError::NotFound(
            "a coluna solicitada não existe".to_owned(),
        ));
    }
    if super::validation::column_is_used_by_formula(&table, id) {
        return Err(ApplicationError::Conflict(
            "esta coluna é usada por uma operação; atualize a operação antes de apagá-la"
                .to_owned(),
        ));
    }
    Ok(repository.delete_column(table_id, id).await?)
}

pub async fn update_column(
    repository: &dyn TableRepository,
    table_id: i64,
    id: i64,
    name: String,
    kind: ColumnKind,
) -> Result<()> {
    let column = Column::new(id, name, kind)
        .map_err(|error| ApplicationError::Validation(error.to_string()))?;
    let table = repository.load_table(table_id).await?;
    table
        .columns
        .iter()
        .find(|candidate| candidate.id == id)
        .ok_or_else(|| ApplicationError::NotFound("a coluna solicitada não existe".to_owned()))?;
    super::validation::validate_column_name(&table, Some(id), &column.name)?;
    if !matches!(&column.kind, ColumnKind::Number | ColumnKind::Currency)
        && super::validation::column_is_used_by_formula(&table, id)
    {
        return Err(ApplicationError::Conflict(
            "esta coluna é usada por uma operação e precisa continuar numérica ou monetária"
                .to_owned(),
        ));
    }
    super::validation::validate_formula_sources(&table, &column.kind, Some(id))?;
    repository
        .update_column(table_id, id, &column.name, &column.kind)
        .await
        .map_err(map_column_write_error)
}

fn map_column_write_error(error: anyhow::Error) -> ApplicationError {
    let message = error.to_string();
    if message.contains("nome de coluna já usado nesta tabela") {
        return ApplicationError::Conflict(
            "já existe uma coluna com este nome nesta tabela".to_owned(),
        );
    }
    if message.contains("opções do select devem ser únicas") {
        return ApplicationError::Conflict("as opções do select devem ter nomes únicos".to_owned());
    }
    ApplicationError::Internal(error)
}
