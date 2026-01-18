mod frontend;
mod models;

mod services;

use std::sync::Arc;
use axum::{Router, serve, routing::{get, post}};
use sqlx::{Pool, Postgres, postgres::PgPoolOptions};
use tower_http::services::ServeDir;
use tokio::net::TcpListener;
use dotenv::dotenv;
use redis::Client;
use crate::{
    frontend::controller::controller::*,
};

pub fn get_env_var(var_name: &str) -> String{
    std::env::var(var_name).unwrap_or_else(|_| panic!("{var_name} must be set"))
}

#[derive(Clone)]
pub struct Config{
    pub db_url: String,
    pub redis_url: String,
}

impl Config{
    pub fn new() -> Self {
        Self{
            db_url: get_env_var("DATABASE_URL"),
            redis_url: get_env_var("REDIS_URL"),
        }
    }
}

pub struct AppState{
    conn: Pool<Postgres>,
    redis: Client,
    env: Config
}

#[tokio::main]
async fn main() {
    dotenv().ok();

    let config = Config::new();

    let conn = match PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.db_url)
        .await{
        Ok(pool) => pool,
        Err(e) => panic!("{e}")
    };

    let redis: Client = match Client::open(
        config.redis_url.clone()
    ){
        Ok(client) => client,
        Err(e) => panic!("{e}")
    };

    let state = Arc::new(AppState{
        conn: conn.clone(),
        redis: redis.clone(),
        env: config.clone()
    });

    let app = Router::new()
        .route("/", get(home))
        .route("/signin", get(sign_in_get).post(sign_in_post))
        .route("/signup", get(sign_up_get).post(sign_up_post))
        .route("/tickets", get(tickets))
        .route("/addticket", get(add_ticket_get).post(add_ticket_post))
        .route("/updateticket/{id}", get(update_ticket_get).post(update_ticket_post))
        .route("/deleteticket/{id}", get(delete_ticket))
        .route("/users", get(users))
        .route("/adduser", get(add_user_get).post(add_user_post))
        .route("/updateuser/{id}", get(change_user_role))
        .route("/deleteuser/{id}", get(delete_user))
        .route("/choose_month", get(choose_month_get).post(choose_month_post))
        .route("/analysis/{year}/{month}", get(analysis))
        .route("/search", post(search))
        .route("/sort", post(change_flag))
        .nest_service("/frontend/css/",ServeDir::new("src/frontend/css"))
        .nest_service("/frontend/html/images/",ServeDir::new("src/frontend/html/images"))
        .with_state(state);

    let listener = TcpListener::bind("127.0.0.1:8081").await.unwrap();
    serve(listener, app).await.unwrap();
}