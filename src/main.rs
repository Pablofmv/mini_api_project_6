mod models;
mod state;
mod handlers;
mod error;

use axum::{
    routing::{get,post},
    Router,
};

use crate::{
    handlers::*,
    state::AppState,
};

use std::sync::{Arc, Mutex};


#[tokio::main]
async fn main() {

    let state = AppState {
        users: Arc::new(Mutex::new(Vec::new())),
    };
    
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/users", get(get_users).post(create_user))
        .route("/users/{id}",get(get_users_by_id))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("server runing on http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .unwrap();

}