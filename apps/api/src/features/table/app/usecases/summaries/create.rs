use crate::features::table::{
    app::{
        error::{ApplicationError, Result},
        interfaces::TableRepository,
    },
    domain::{ColumnKind, SummaryDefinition, SummaryOperation, SummarySource},
};

pub async fn create_summary(
    repository: &dyn TableRepository,
    table_id: i64,
    mut summary: SummaryDefinition,
) -> Result<i64> {
    summary.title = summary.title.trim().to_owned();
    if summary.title.is_empty() || summary.title.chars().count() > 48 {
        return Err(ApplicationError::Validation(
            "o título do resumo deve ter entre 1 e 48 caracteres".to_owned(),
        ));
    }
    let table = repository.load_table(table_id).await?;
    match &summary.source {
        SummarySource::Table {
            operation,
            value_column_id,
            filter_column_id,
            filter_value,
        } => {
            let value_column = table
                .columns
                .iter()
                .find(|column| column.id == *value_column_id)
                .ok_or_else(|| {
                    ApplicationError::Validation(
                        "selecione uma coluna de cálculo válida".to_owned(),
                    )
                })?;
            if *operation != SummaryOperation::Count
                && !matches!(
                    &value_column.kind,
                    ColumnKind::Number | ColumnKind::Currency | ColumnKind::Formula { .. }
                )
            {
                return Err(ApplicationError::Validation(
                    "esta operação exige uma coluna numérica ou monetária".to_owned(),
                ));
            }
            validate_filter(&table.columns, *filter_column_id, filter_value)?;
        }
        SummarySource::Formula { expression } => validate_expression(&table.summaries, expression)?,
    }
    summary.id = 0;
    Ok(repository.insert_summary(table_id, &summary).await?)
}

mod validation;

use self::validation::{validate_expression, validate_filter};
