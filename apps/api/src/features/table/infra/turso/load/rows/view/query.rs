use crate::features::table::{
    app::interfaces::TableViewQuery,
    domain::{ArithmeticOperator, Column, ColumnFormulaToken, ColumnKind},
};

pub(super) fn row_query(
    table_id: i64,
    query: &TableViewQuery,
    columns: &[Column],
) -> (String, Vec<turso::Value>) {
    let mut sql = String::from("SELECT r.id FROM ledger_rows r");
    let mut params = vec![turso::Value::Integer(table_id)];
    let mut conditions = vec!["r.table_id=?1".to_owned()];
    for filter in &query.filters {
        let value_param = params.len() + 1;
        let column_param = value_param + 1;
        conditions.push(format!("EXISTS (SELECT 1 FROM ledger_cells f WHERE f.row_id=r.id AND f.column_id=?{column_param} AND f.value=?{value_param})"));
        params.extend([
            turso::Value::Text(filter.value.clone()),
            turso::Value::Integer(filter.column_id),
        ]);
    }
    if let Some(id) = query.sort_column_id {
        let order = append_sort(&mut sql, &mut params, id, query, columns);
        sql.push_str(&format!(" WHERE {}", conditions.join(" AND ")));
        sql.push_str(&order);
    } else {
        sql.push_str(&format!(
            " WHERE {} ORDER BY r.position, r.id",
            conditions.join(" AND ")
        ));
    }
    (sql, params)
}

fn append_sort(
    sql: &mut String,
    params: &mut Vec<turso::Value>,
    id: i64,
    query: &TableViewQuery,
    columns: &[Column],
) -> String {
    let param = params.len() + 1;
    let column = columns.iter().find(|column| column.id == id);
    let formula = column.and_then(|column| match &column.kind {
        ColumnKind::Formula { expression } => Some(formula_sql(expression)),
        _ => None,
    });
    let numeric = column.is_some_and(|column| {
        matches!(
            &column.kind,
            ColumnKind::Number | ColumnKind::Currency | ColumnKind::Formula { .. }
        )
    });
    let is_formula = formula.is_some();
    let value = formula.unwrap_or_else(|| {
        if numeric {
            "CAST(s.value AS REAL)".into()
        } else {
            "s.value COLLATE NOCASE".into()
        }
    });
    if !is_formula {
        sql.push_str(&format!(
            " LEFT JOIN ledger_cells s ON s.row_id=r.id AND s.column_id=?{param}"
        ));
        params.push(turso::Value::Integer(id));
    }
    let empty = if numeric && is_formula {
        format!("{value} IS NULL")
    } else if numeric {
        "s.value IS NULL OR s.value=''".into()
    } else {
        "s.value IS NULL OR s.value=''".into()
    };
    let direction = if query.sort_direction.as_deref() == Some("desc") {
        "DESC"
    } else {
        "ASC"
    };
    format!(" ORDER BY CASE WHEN {empty} THEN 1 ELSE 0 END, {value} {direction}, r.position, r.id")
}

fn formula_sql(tokens: &[ColumnFormulaToken]) -> String {
    let parts = tokens.iter().map(|token| match token {
        ColumnFormulaToken::Column(id) => format!("CAST(NULLIF((SELECT value FROM ledger_cells WHERE row_id=r.id AND column_id={id}), '') AS REAL)"),
        ColumnFormulaToken::Operator(operator) => operator_sql(*operator).to_owned(),
    }).collect::<Vec<_>>().join("");
    format!("({parts})")
}

fn operator_sql(operator: ArithmeticOperator) -> &'static str {
    match operator {
        ArithmeticOperator::Add => " + ",
        ArithmeticOperator::Subtract => " - ",
        ArithmeticOperator::Multiply => " * ",
        ArithmeticOperator::Divide => " / ",
    }
}
