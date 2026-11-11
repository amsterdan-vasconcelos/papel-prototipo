use crate::features::table::{
    app::{
        error::{ApplicationError, Result},
        interfaces::TableRepository,
    },
    domain::{SummaryExpressionToken, SummarySource},
};

pub async fn delete_summary(
    repository: &dyn TableRepository,
    table_id: i64,
    id: i64,
) -> Result<()> {
    let table = repository.load_table(table_id).await?;
    if !table.summaries.iter().any(|summary| summary.id == id) {
        return Err(ApplicationError::NotFound(
            "o resumo solicitado não existe".to_owned(),
        ));
    }
    if table.summaries.iter().any(|summary| match &summary.source {
        SummarySource::Formula { expression } => expression
            .iter()
            .any(|token| token == &SummaryExpressionToken::Summary(id)),
        SummarySource::Table { .. } => false,
    }) {
        return Err(ApplicationError::Conflict(
            "o resumo é usado por outra fórmula e não pode ser removido ainda".to_owned(),
        ));
    }
    Ok(repository.delete_summary(table_id, id).await?)
}
