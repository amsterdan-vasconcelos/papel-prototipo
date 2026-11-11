use axum::Json;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(info(title = "Fluxo API", version = "1.0.0"))]
struct RootDocument;

pub fn document() -> utoipa::openapi::OpenApi {
    let mut document = RootDocument::openapi();
    document.merge(crate::features::auth::presentation::OpenApiDoc::openapi());
    document.merge(crate::features::workspace::presentation::OpenApiDoc::openapi());
    document.merge(crate::features::document::presentation::OpenApiDoc::openapi());
    document.merge(crate::features::table::presentation::OpenApiDoc::openapi());
    document
}

pub async fn serve() -> Json<utoipa::openapi::OpenApi> {
    Json(document())
}

pub fn json() -> Result<String, serde_json::Error> {
    document().to_pretty_json()
}
