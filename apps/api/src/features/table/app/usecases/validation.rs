use crate::features::table::{
    app::error::{ApplicationError, Result},
    domain::{ColumnFormulaToken, ColumnKind, TableSnapshot},
};

pub(super) fn column_is_used_by_formula(table: &TableSnapshot, id: i64) -> bool {
    table.columns.iter().any(|column| match &column.kind {
        ColumnKind::Formula { expression } => expression.iter().any(
            |token| matches!(token, ColumnFormulaToken::Column(source_id) if *source_id == id),
        ),
        _ => false,
    })
}

pub(super) fn validate_column_name(
    table: &TableSnapshot,
    id: Option<i64>,
    name: &str,
) -> Result<()> {
    if table
        .columns
        .iter()
        .any(|column| Some(column.id) != id && column.name.eq_ignore_ascii_case(name.trim()))
    {
        return Err(ApplicationError::Conflict(
            "já existe uma coluna com este nome nesta tabela".to_owned(),
        ));
    }
    Ok(())
}

pub(super) fn validate_formula_sources(
    table: &TableSnapshot,
    kind: &ColumnKind,
    column_id: Option<i64>,
) -> Result<()> {
    let ColumnKind::Formula { expression } = kind else {
        return Ok(());
    };
    if expression.len() < 3 || expression.len().is_multiple_of(2) {
        return Err(ApplicationError::Validation(
            "a operação precisa ter ao menos uma operação entre colunas".to_owned(),
        ));
    }
    for (index, token) in expression.iter().enumerate() {
        match (index % 2, token) {
            (0, ColumnFormulaToken::Column(source_id)) => {
                validate_formula_column(table, *source_id, column_id)?;
            }
            (1, ColumnFormulaToken::Operator(_)) => {}
            _ => return Err(invalid_formula_order()),
        }
    }
    Ok(())
}

fn validate_formula_column(
    table: &TableSnapshot,
    source_id: i64,
    column_id: Option<i64>,
) -> Result<()> {
    if Some(source_id) == column_id {
        return Err(ApplicationError::Validation(
            "uma coluna não pode usar a si mesma na operação".to_owned(),
        ));
    }
    let source = table
        .columns
        .iter()
        .find(|candidate| candidate.id == source_id)
        .ok_or_else(|| {
            ApplicationError::Validation("a operação referencia uma coluna indisponível".to_owned())
        })?;
    if !matches!(&source.kind, ColumnKind::Number | ColumnKind::Currency) {
        return Err(ApplicationError::Validation(
            "as operações exigem colunas numéricas ou monetárias".to_owned(),
        ));
    }
    Ok(())
}

fn invalid_formula_order() -> ApplicationError {
    ApplicationError::Validation("a operação deve alternar entre colunas e operadores".to_owned())
}
