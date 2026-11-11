use crate::features::table::{
    app::error::{ApplicationError, Result},
    domain::{Column, ColumnKind, SummaryDefinition, SummaryExpressionToken},
};

pub(super) fn validate_filter(
    columns: &[Column],
    column_id: Option<i64>,
    value: &str,
) -> Result<()> {
    let Some(column_id) = column_id else {
        return Ok(());
    };
    let column = columns
        .iter()
        .find(|column| column.id == column_id)
        .ok_or_else(|| {
            ApplicationError::Validation("selecione uma coluna de filtro válida".to_owned())
        })?;
    if value.is_empty() {
        return Err(ApplicationError::Validation(
            "informe o valor usado no filtro".to_owned(),
        ));
    }
    if let ColumnKind::Select { options } = &column.kind
        && !options.iter().any(|option| option == value)
    {
        return Err(ApplicationError::Validation(
            "escolha um valor existente na coluna de filtro".to_owned(),
        ));
    }
    Ok(())
}

pub(super) fn validate_expression(
    summaries: &[SummaryDefinition],
    expression: &[SummaryExpressionToken],
) -> Result<()> {
    if expression.len() < 3 || expression.len().is_multiple_of(2) {
        return Err(ApplicationError::Validation(
            "a fórmula precisa ter ao menos dois resumos e uma operação".to_owned(),
        ));
    }
    for (index, token) in expression.iter().enumerate() {
        match (index % 2, token) {
            (0, SummaryExpressionToken::Summary(id))
                if summaries.iter().any(|item| item.id == *id) => {}
            (1, SummaryExpressionToken::Operator(_)) => {}
            (0, SummaryExpressionToken::Summary(_)) => {
                return Err(ApplicationError::Validation(
                    "a fórmula referencia um resumo indisponível".to_owned(),
                ));
            }
            _ => {
                return Err(ApplicationError::Validation(
                    "a fórmula deve alternar entre resumos e operações".to_owned(),
                ));
            }
        }
    }
    Ok(())
}
