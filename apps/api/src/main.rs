mod error;
mod features;
mod openapi;
mod routes;

use crate::features::{
    auth::{
        app::interfaces::AuthRepository, infra::ResendVerificationEmail, presentation::AuthState,
    },
    document::app::interfaces::DocumentRepository,
    editing::app::interfaces::EditingRepository,
    table::{app::interfaces::TableRepository, infra::TursoTableRepository},
    workspace::app::interfaces::WorkspaceRepository,
};
use anyhow::Context;
use axum::serve;
use std::{env, sync::Arc};
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    if env::args().any(|argument| argument == "--export-openapi") {
        println!("{}", openapi::json()?);
        return Ok(());
    }
    let repository_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let env_path = repository_root.join(".env");
    dotenvy::from_path(env_path).ok();
    let database_path = env::var("FLUXO_DB_PATH")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("data/fluxo.db"));
    let database_path = if database_path.is_absolute() {
        database_path
    } else {
        repository_root.join(database_path)
    };
    let database = TursoTableRepository::open(database_path)
        .await
        .context("não foi possível iniciar o banco Turso local")?;
    let database = Arc::new(database);
    let repository: Arc<dyn TableRepository> = database.clone();
    let workspaces: Arc<dyn WorkspaceRepository> = database.clone();
    let documents: Arc<dyn DocumentRepository> = database.clone();
    let editing: Arc<dyn EditingRepository> = database.clone();
    let auth_repository: Arc<dyn AuthRepository> = database;
    let auth = AuthState {
        repo: auth_repository,
        email: Arc::new(ResendVerificationEmail::from_env()),
        editing,
    };
    let app =
        routes::router(repository, workspaces, documents, auth).layer(CorsLayer::permissive());
    let address = env::var("FLUXO_API_ADDR").unwrap_or_else(|_| "127.0.0.1:8000".to_owned());
    let listener = tokio::net::TcpListener::bind(&address).await?;
    println!("API Fluxo disponível em http://{address}/api/v1");
    serve(listener, app).await?;
    Ok(())
}
