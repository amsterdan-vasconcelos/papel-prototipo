use crate::{error::ApiError, features::table::app::interfaces::TableFilterName};

pub(super) fn parse_view_query(
    query: &str,
) -> Result<(Option<String>, Option<String>, Vec<TableFilterName>), ApiError> {
    let (mut sort_name, mut direction, mut filters) = (None, None, Vec::new());
    let mut pending_name = None;
    let pairs = form_urlencoded::parse(query.as_bytes()).collect::<Vec<_>>();
    for (index, (key, value)) in pairs.iter().enumerate() {
        match key.as_ref() {
            "sort" => sort_name = Some(value.to_lowercase()),
            "direction" => direction = Some(value.clone().into_owned()),
            "sort_column_id" | "sort_direction" => {
                return Err(ApiError::Validation(
                    "Use os parâmetros sort e direction para ordenar.".into(),
                ));
            }
            "filter"
                if !matches!(pairs.get(index + 1), Some((next, _)) if next == "option")
                    && value.contains(':') =>
            {
                let (name, option) = value.split_once(':').expect("contains checked");
                filters.push(named_filter(name, option)?);
            }
            "filter" => pending_name = Some(value.to_string()),
            "option" => {
                let name = pending_name.take().ok_or_else(|| {
                    ApiError::Validation("A opção precisa vir depois do nome da coluna.".into())
                })?;
                filters.push(named_filter(&name, &value)?);
            }
            _ => {}
        }
    }
    if pending_name.is_some() {
        return Err(ApiError::Validation(
            "Informe a opção para a coluna do filtro.".into(),
        ));
    }
    Ok((sort_name, direction, filters))
}

fn named_filter(name: &str, value: &str) -> Result<TableFilterName, ApiError> {
    if name.trim().is_empty() || value.is_empty() {
        return Err(ApiError::Validation(
            "Informe a coluna e a opção do filtro.".into(),
        ));
    }
    Ok(TableFilterName {
        column_name: name.trim().to_lowercase(),
        value: value.to_owned(),
    })
}
