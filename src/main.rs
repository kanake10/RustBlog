mod db;
mod models;
mod routes;
mod services;
mod state;
mod utils;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = db::create_pool(&database_url)
        .await
        .expect("Failed to connect to database");

    println!("Database connected successfully!");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run database migrations");

    println!("Database migrations completed successfully!");

    let auth_service = services::auth_service::AuthService::new(pool.clone());

    let comment_service = services::comment_service::CommentService::new(pool.clone());

    let app_state = state::AppState {
        db: pool.clone(),
        auth_service,
        comment_service,
    };

    let app = routes::create_router(app_state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind address");

    println!("Server running at http://127.0.0.1:3000");

    axum::serve(listener, app).await.expect("Server failed");
}
