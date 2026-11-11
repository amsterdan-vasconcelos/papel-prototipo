mod columns;
mod rows;
mod summaries;
mod validation;

pub use columns::{create_column, delete_column, update_column};
pub use rows::{create_row, delete_row, update_cell};
pub use summaries::{create_summary, delete_summary};

use crate::features::table::{
    app::{
        error::{ApplicationError, Result},
        interfaces::{TableFilter, TableRepository, TableViewQuery, TableViewRequest},
    },
    domain::{ColumnKind, TableSnapshot},
};

pub async fn load_table(repository: &dyn TableRepository, table_id: i64) -> Result<TableSnapshot> {
    Ok(repository.load_table(table_id).await?)
}

pub async fn load_table_view(
    repository: &dyn TableRepository,
    table_id: i64,
    request: TableViewRequest,
) -> Result<TableSnapshot> {
    let columns = repository.load_columns(table_id).await?;
    let sort_column_id = if let Some(name) = &request.sort_column_name {
        let matches = columns
            .iter()
            .filter(|column| column.name.to_lowercase() == *name)
            .collect::<Vec<_>>();
        if matches.is_empty() {
            return Err(ApplicationError::Validation(
                "A coluna de ordenação não existe.".into(),
            ));
        }
        if matches.len() > 1 {
            return Err(ApplicationError::Validation(
                "Há mais de uma coluna com este nome; renomeie as colunas para ordenar.".into(),
            ));
        }
        Some(matches[0].id)
    } else {
        if request.sort_direction.is_some() {
            return Err(ApplicationError::Validation(
                "Informe a coluna que deseja ordenar.".into(),
            ));
        }
        None
    };
    if let Some(id) = sort_column_id {
        columns
            .iter()
            .find(|column| column.id == id)
            .ok_or_else(|| {
                ApplicationError::Validation("A coluna de ordenação não existe.".into())
            })?;
        if !matches!(request.sort_direction.as_deref(), Some("asc" | "desc")) {
            return Err(ApplicationError::Validation(
                "Direção de ordenação inválida.".into(),
            ));
        }
    }
    let mut filters = Vec::with_capacity(request.filters.len());
    for filter in &request.filters {
        let column = columns
            .iter()
            .find(|column| column.name.to_lowercase() == filter.column_name)
            .ok_or_else(|| ApplicationError::Validation("A coluna de filtro não existe.".into()))?;
        if columns
            .iter()
            .filter(|item| item.name.to_lowercase() == filter.column_name)
            .count()
            > 1
        {
            return Err(ApplicationError::Validation(
                "Há mais de uma coluna com este nome; renomeie as colunas para filtrar.".into(),
            ));
        }
        if !matches!(&column.kind, ColumnKind::Select { options } if options.contains(&filter.value))
        {
            return Err(ApplicationError::Validation(
                "A opção de filtro não existe nesta coluna.".into(),
            ));
        }
        filters.push(TableFilter {
            column_id: column.id,
            value: filter.value.clone(),
        });
    }
    let query = TableViewQuery {
        sort_column_id,
        sort_direction: request.sort_direction,
        filters,
    };
    Ok(repository.load_table_view(table_id, &query).await?)
}
