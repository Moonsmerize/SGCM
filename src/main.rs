use axum::{
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::get,
    Router,
};
use askama::Template;
use std::net::SocketAddr;
use tower_http::services::ServeDir;

// Plantillas para cada página

#[derive(Template)]
#[template(path = "index.html")] 
struct IndexTemplate;

#[derive(Template)]
#[template(path = "pacientes.html")]
struct PacientesTemplate;

#[derive(Template)]
#[template(path = "medicos.html")]
struct MedicosTemplate;

#[derive(Template)]
#[template(path = "citas.html")]
struct CitasTemplate;


// Implementaciones de IntoResponse

impl IntoResponse for IndexTemplate {
    fn into_response(self) -> axum::response::Response {
        match self.render() {
            Ok(html) => Html(html).into_response(),
            Err(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to render template. Error: {}", err),
            )
                .into_response(),
        }
    }
}

impl IntoResponse for PacientesTemplate {
    fn into_response(self) -> axum::response::Response {
        match self.render() {
            Ok(html) => Html(html).into_response(),
            Err(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to render template. Error: {}", err),
            )
                .into_response(),
        }
    }
}

impl IntoResponse for MedicosTemplate {
    fn into_response(self) -> axum::response::Response {
        match self.render() {
            Ok(html) => Html(html).into_response(),
            Err(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to render template. Error: {}", err),
            )
                .into_response(),
        }
    }
}

impl IntoResponse for CitasTemplate {
    fn into_response(self) -> axum::response::Response {
        match self.render() {
            Ok(html) => Html(html).into_response(),
            Err(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to render template. Error: {}", err),
            )
                .into_response(),
        }
    }
}


// Configuración del Servidor
#[tokio::main]
async fn main() {
    let static_service = ServeDir::new("static");
    let app = Router::new()
        .route("/", get(root))
        .route("/pacientes", get(mostrar_pacientes))
        .route("/medicos", get(mostrar_medicos))
        .route("/citas", get(mostrar_citas))
        .nest_service("/static", static_service);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Servidor escuchando en http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// Handlers para cada ruta

async fn root() -> impl IntoResponse {
    IndexTemplate
}

async fn mostrar_pacientes() -> impl IntoResponse {
    PacientesTemplate
}

async fn mostrar_medicos() -> impl IntoResponse {
    MedicosTemplate
}

async fn mostrar_citas() -> impl IntoResponse {
    CitasTemplate
}