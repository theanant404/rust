use axum::{
    response::Json,
    routing::{get, post},
    Router,
};
use mongodb::Collection;
use serde::Serialize;

mod db;
mod route;

#[derive(Clone)]
pub struct AppState {
    pub users: Collection<route::auth::UserDocument>,
}

#[derive(Serialize)]
struct Response {
    message: String,
    status: u16,
    success: bool,
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    let client = db::connect().await.unwrap_or_else(|err| {
        eprintln!("Database connection failed: {err}");
        std::process::exit(1);
    });

    db::verify_connection(&client).await.unwrap_or_else(|err| {
        eprintln!("Database ping failed: {err}");
        std::process::exit(1);
    });

    let database = client.database("rust");
    let users = database.collection::<route::auth::UserDocument>("users");
    let state = AppState { users };

    // build our application with a route
    let app = Router::new()
        .route("/", get(server_status))
        .route("/register", post(route::auth::create_user))
        .route("/login", post(route::auth::login_user))
        .route("/users", get(route::user::get_all_users))
        .route(
            "/users/:id",
            get(route::user::get_user_by_id)
                .delete(route::user::delete_user)
                .put(route::user::edit_user),
        )
        .with_state(state); // this is for sharing state across handlers, such as a database connection pool

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}



async fn server_status() -> Json<Response> {
    let response = Response {
        message: "Server is running".to_string(),
        status: 200,
        success: true,
    };
    Json(response)
}
