use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

use super::{numeric, numeric::format_canonical_currency};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ColumnKind {
    Text,
    Number,
    Currency,
    Select { options: Vec<String> },
    Formula { expression: Vec<ColumnFormulaToken> },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ColumnFormulaToken {
    Column(i64),
    Operator(super::ArithmeticOperator),
}

impl ColumnKind {
    pub fn validate_definition(&self) -> Result<()> {
        match self {
            Self::Select { options }
                if options.is_empty() || options.iter().any(|option| option.trim().is_empty()) =>
            {
                bail!("adicione opções válidas para a coluna select")
            }
            Self::Select { options }
                if options.iter().enumerate().any(|(index, option)| {
                    options[..index]
                        .iter()
                        .any(|existing| existing.trim().eq_ignore_ascii_case(option.trim()))
                }) =>
            {
                bail!("as opções do select devem ter nomes únicos")
            }
            Self::Formula { expression }
                if expression.len() < 3
                    || expression.len().is_multiple_of(2)
                    || expression.iter().enumerate().any(|(index, token)| {
                        !matches!(
                            (index % 2, token),
                            (0, ColumnFormulaToken::Column(_))
                                | (1, ColumnFormulaToken::Operator(_))
                        )
                    }) =>
            {
                bail!("a operação precisa alternar coluna e operador")
            }
            _ => {}
        }
        Ok(())
    }

    pub fn validate_value(&self, value: &str) -> Result<String> {
        if value.is_empty() {
            return Ok(String::new());
        }
        match self {
            Self::Text => Ok(value.to_owned()),
            Self::Number => Ok(numeric::parse_number(value)?.to_string()),
            Self::Currency => Ok(format_canonical_currency(numeric::parse_currency_cents(
                value,
            )?)),
            Self::Select { options } if options.iter().any(|option| option == value) => {
                Ok(value.to_owned())
            }
            Self::Select { .. } => bail!("selecione um valor válido para a coluna"),
            Self::Formula { .. } => bail!("colunas de operação são calculadas automaticamente"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Column {
    pub id: i64,
    pub name: String,
    pub kind: ColumnKind,
}

impl Column {
    pub fn new(id: i64, name: String, kind: ColumnKind) -> Result<Self> {
        let name = name.trim().to_owned();
        if name.is_empty() {
            bail!("informe um nome para a coluna");
        }
        if name.chars().count() > 48 {
            bail!("o nome da coluna deve ter até 48 caracteres");
        }
        kind.validate_definition()?;
        Ok(Self { id, name, kind })
    }
}
