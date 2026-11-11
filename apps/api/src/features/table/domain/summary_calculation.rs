use super::{Column, ColumnKind, Summary, TableRow};

pub(super) fn calculate_summary(columns: &[Column], rows: &[TableRow]) -> Summary {
    let Some(amount_column) = columns
        .iter()
        .find(|column| column.kind == ColumnKind::Currency)
    else {
        return Summary::default();
    };
    let flow_column = columns.iter().find(|column| match &column.kind {
        ColumnKind::Select { options } => {
            options.iter().any(|value| is_income(value))
                && options.iter().any(|value| is_expense(value))
        }
        _ => false,
    });
    let Some(flow_column) = flow_column else {
        return Summary::default();
    };
    let mut summary = Summary {
        can_summarize: true,
        ..Summary::default()
    };
    for row in rows {
        let Ok(amount) = super::parse_currency_cents(row.value(amount_column.id)) else {
            continue;
        };
        match row.value(flow_column.id) {
            flow if is_income(flow) => summary.income_cents += amount.abs(),
            flow if is_expense(flow) => summary.expense_cents += amount.abs(),
            _ => {}
        }
    }
    summary.balance_cents = summary.income_cents - summary.expense_cents;
    summary
}

fn is_income(value: &str) -> bool {
    matches!(
        normalized_label(value).as_str(),
        "entrada" | "receita" | "income"
    )
}

fn is_expense(value: &str) -> bool {
    matches!(
        normalized_label(value).as_str(),
        "saida" | "despesa" | "expense"
    )
}

fn normalized_label(value: &str) -> String {
    value
        .trim()
        .to_lowercase()
        .replace('í', "i")
        .replace('á', "a")
        .replace('é', "e")
        .replace('ó', "o")
        .replace('ú', "u")
}
