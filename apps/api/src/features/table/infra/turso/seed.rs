use anyhow::Result;
use turso::Connection;

pub(super) async fn example_table(connection: &Connection) -> Result<()> {
    let description = insert_column(connection, "Descrição", "text", "[]", 0).await?;
    let flow = insert_column(connection, "Tipo", "select", r#"["Entrada","Saída"]"#, 1).await?;
    let amount = insert_column(connection, "Valor", "currency", "[]", 2).await?;
    seed_row(
        connection,
        [description, flow, amount],
        ["Venda de produto", "Entrada", "480.00"],
        0,
    )
    .await?;
    seed_row(
        connection,
        [description, flow, amount],
        ["Compra de material", "Saída", "125.00"],
        1,
    )
    .await?;
    seed_row(
        connection,
        [description, flow, amount],
        ["Serviço realizado", "Entrada", "350.00"],
        2,
    )
    .await
}

async fn insert_column(
    connection: &Connection,
    name: &str,
    kind: &str,
    options: &str,
    position: i64,
) -> Result<i64> {
    connection.execute(
        "INSERT INTO ledger_columns (name, kind, options_json, position) VALUES (?1, ?2, ?3, ?4)",
        (name, kind, options, position),
    ).await?;
    Ok(connection.last_insert_rowid())
}

async fn seed_row(
    connection: &Connection,
    columns: [i64; 3],
    values: [&str; 3],
    position: i64,
) -> Result<()> {
    connection
        .execute(
            "INSERT INTO ledger_rows (position) VALUES (?1)",
            (position,),
        )
        .await?;
    let row_id = connection.last_insert_rowid();
    for (column_id, value) in columns.into_iter().zip(values) {
        connection
            .execute(
                "INSERT INTO ledger_cells (row_id, column_id, value) VALUES (?1, ?2, ?3)",
                (row_id, column_id, value),
            )
            .await?;
    }
    Ok(())
}
