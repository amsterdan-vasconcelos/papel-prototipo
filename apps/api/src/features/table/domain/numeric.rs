use anyhow::{Result, bail};

pub fn parse_number(value: &str) -> Result<f64> {
    let number = normalize_decimal_input(value)
        .parse::<f64>()
        .map_err(|_| anyhow::anyhow!("informe um número válido"))?;
    if !number.is_finite() {
        bail!("informe um número válido")
    }
    Ok(number)
}

pub fn parse_currency_cents(value: &str) -> Result<i64> {
    let amount = normalize_decimal_input(value)
        .parse::<f64>()
        .map_err(|_| anyhow::anyhow!("informe um valor monetário válido"))?;
    if !amount.is_finite() || amount.abs() > (i64::MAX as f64 / 100.0) {
        bail!("informe um valor monetário válido")
    }
    Ok((amount * 100.0).round() as i64)
}

fn normalize_decimal_input(value: &str) -> String {
    let trimmed = value.trim().replace(['R', '$', ' '], "");
    if trimmed.contains(',') {
        trimmed.replace('.', "").replace(',', ".")
    } else {
        trimmed
    }
}

pub(super) fn format_canonical_currency(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let absolute = cents.unsigned_abs();
    format!("{sign}{}.{:02}", absolute / 100, absolute % 100)
}
