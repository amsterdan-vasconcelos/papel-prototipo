use anyhow::Result;
use turso::Connection;

pub(super) async fn ensure(connection: &Connection) -> Result<()> {
    for statement in column_name_triggers() {
        connection.execute(&statement, ()).await?;
    }
    for statement in select_option_triggers() {
        connection.execute(&statement, ()).await?;
    }
    for statements in [
        trigger(
            "workspace_folders",
            "folder",
            "workspace_folders",
            "workspace_tables",
            "workspace_documents",
        ),
        trigger(
            "workspace_tables",
            "table",
            "workspace_folders",
            "workspace_tables",
            "workspace_documents",
        ),
        trigger(
            "workspace_documents",
            "document",
            "workspace_folders",
            "workspace_tables",
            "workspace_documents",
        ),
    ] {
        for statement in statements {
            connection.execute(&statement, ()).await?;
        }
    }
    Ok(())
}

fn select_option_triggers() -> [String; 2] {
    let duplicate = "NEW.kind='select' AND EXISTS(SELECT 1 FROM json_each(NEW.options_json) GROUP BY lower(trim(value)) HAVING COUNT(*)>1)";
    [
        format!(
            "CREATE TRIGGER IF NOT EXISTS unique_select_option_insert BEFORE INSERT ON ledger_columns WHEN {duplicate} BEGIN SELECT RAISE(ABORT,'opções do select devem ser únicas'); END"
        ),
        format!(
            "CREATE TRIGGER IF NOT EXISTS unique_select_option_update BEFORE UPDATE OF kind,options_json ON ledger_columns WHEN {duplicate} BEGIN SELECT RAISE(ABORT,'opções do select devem ser únicas'); END"
        ),
    ]
}

fn column_name_triggers() -> [String; 2] {
    let duplicate = "EXISTS(SELECT 1 FROM ledger_columns WHERE table_id=NEW.table_id AND lower(trim(name))=lower(trim(NEW.name))";
    [
        format!(
            "CREATE TRIGGER IF NOT EXISTS unique_column_name_insert BEFORE INSERT ON ledger_columns WHEN {duplicate}) BEGIN SELECT RAISE(ABORT,'nome de coluna já usado nesta tabela'); END"
        ),
        format!(
            "CREATE TRIGGER IF NOT EXISTS unique_column_name_update BEFORE UPDATE OF name,table_id ON ledger_columns WHEN {duplicate} AND id<>NEW.id) BEGIN SELECT RAISE(ABORT,'nome de coluna já usado nesta tabela'); END"
        ),
    ]
}

fn trigger(target: &str, kind: &str, folders: &str, tables: &str, documents: &str) -> [String; 2] {
    let mut conditions = Vec::new();
    for source in [folders, tables, documents] {
        let exclude_self = if source == target {
            " AND id<>NEW.id"
        } else {
            ""
        };
        conditions.push(format!(
            "EXISTS(SELECT 1 FROM {source} WHERE workspace_id=NEW.workspace_id AND lower(name)=lower(NEW.name){exclude_self})"
        ));
    }
    let condition = conditions.join(" OR ");
    [
        format!(
            "CREATE TRIGGER IF NOT EXISTS unique_{kind}_name_insert BEFORE INSERT ON {target} WHEN {condition} BEGIN SELECT RAISE(ABORT,'nome já usado neste workspace'); END"
        ),
        format!(
            "CREATE TRIGGER IF NOT EXISTS unique_{kind}_name_update BEFORE UPDATE OF name,workspace_id ON {target} WHEN {condition} BEGIN SELECT RAISE(ABORT,'nome já usado neste workspace'); END"
        ),
    ]
}
