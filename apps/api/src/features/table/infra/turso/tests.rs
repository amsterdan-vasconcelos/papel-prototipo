use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::features::table::{app::interfaces::TableRepository, domain::ColumnKind};

use super::TursoTableRepository;

#[tokio::test]
async fn one_insert_column_call_persists_exactly_one_column() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock must be after UNIX epoch")
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "planilha-local-column-insert-{}-{nonce}.db",
        std::process::id(),
    ));
    let repository = TursoTableRepository::open(&path)
        .await
        .expect("temporary local Turso database should open");
    let before = repository
        .load_table()
        .await
        .expect("table should load")
        .columns
        .len();
    repository
        .insert_column(before as i64, "Teste", &ColumnKind::Text)
        .await
        .expect("one column insert should succeed");
    let after = repository
        .load_table()
        .await
        .expect("table should reload")
        .columns
        .len();
    assert_eq!(after, before + 1);
    drop(repository);
    let _ = fs::remove_file(&path);
    let _ = fs::remove_file(path.with_extension("db-wal"));
    let _ = fs::remove_file(path.with_extension("db-shm"));
}
