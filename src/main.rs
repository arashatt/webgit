//! Run with
//!
//! ```not_rust
//! cargo run -p example-form
//! ```

use askama::Template;
use axum::response::IntoResponse;
use axum::{
    Router, ServiceExt,
    extract::Request,
    extract::{Form, Path},
    http::StatusCode,
    response::Html,
    routing::get,
};
use serde::Deserialize;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
mod git;
mod html;
use git::repository::Repository as Repo;
use html::html::Tree;
use tower_http::normalize_path::NormalizePathLayer;
use tower_http::services::ServeDir;
use tower_layer::Layer;

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("{}=debug", env!("CARGO_CRATE_NAME")).into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // build our application with some routes
    let app = NormalizePathLayer::trim_trailing_slash().layer(app());

    // run it
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    tracing::debug!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, ServiceExt::<Request>::into_make_service(app))
        .await
        .unwrap();
}

fn app() -> Router {
    Router::new()
        .route("/{reponame}", get(index))
        .route("/{reponame}/tree/{*filepath}", get(index))
        .route("/{reponame}/tree", get(index))
        .route("/{reponame}/{*filepath}", get(blob))
        .nest_service("/static/", ServeDir::new("static"))
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
struct Input {
    name: String,
    email: String,
}

async fn index(Path(mut name): Path<Vec<String>>) -> (StatusCode, Html<String>) {
    // the first one is always git repository name, the second if any is the path on git repo Tree.
    let repo = Repo::open(name.remove(0)).unwrap();
    let tree = Tree::new(repo, name.pop());
    match tree {
        Ok(tree) => (StatusCode::OK, Html(tree.render().unwrap())),
        Err(e) => {
            let error = html::html::Error::from(e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Html(error.render().unwrap()),
            )
        }
    }
}
fn tree(tree: &git2::Tree<'_>, p: String) {}

async fn blob(Path((id, blob)): Path<(String, String)>) -> impl IntoResponse {
    let repo = Repo::open(id).unwrap();
    let tree = repo.tree().unwrap();
    match tree.get_name(&blob){
        Some(o) => {let object = o;

    let id = object.id();
    let blob = repo.repo().unwrap().find_blob(id).unwrap();
    dbg!(blob.content());
    let content = String::from_utf8(blob.content().to_vec());
    (StatusCode::OK, Html(content.unwrap()))

        },
        None => {
            let error = html::html::Error::from(git2::Error::from_str("Not Found"));
            (StatusCode::NOT_FOUND, Html(error.render().unwrap()))

        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{self, Request, StatusCode},
    };
    use http_body_util::BodyExt;
    use tower::ServiceExt; // for `call`, `oneshot`, and `ready` // for `collect`

    #[tokio::test]
    async fn test_get() {
        let app = app();

        let response = app
            .oneshot(Request::get("/").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let body = std::str::from_utf8(&body).unwrap();

        assert!(body.contains(r#"<input type="submit" value="Subscribe!">"#));
    }

    #[tokio::test]
    async fn test_post() {
        let app = app();

        let response = app
            .oneshot(
                Request::post("/")
                    .header(
                        http::header::CONTENT_TYPE,
                        mime::APPLICATION_WWW_FORM_URLENCODED.as_ref(),
                    )
                    .body(Body::from("name=foo&email=bar@axum"))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let body = std::str::from_utf8(&body).unwrap();

        assert_eq!(body, "email='bar@axum'\nname='foo'\n");
    }
}
