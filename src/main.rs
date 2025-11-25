use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use sqlx::{SqlitePool, types::uuid::Uuid};

#[derive(Clone)]
struct AppState {
    db: SqlitePool,
}

#[tokio::main]
async fn main() {
    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS comments (
            id UUID PRIMARY KEY,
            author TEXT NOT NULL,
            content TEXT NOT NULL
        );
        "#,
    )
    .execute(&pool)
    .await
    .unwrap();

    // build our application with a route
    let app = Router::new()
        // `GET /` goes to `root`
        .route("/", get(root))
        // `POST /comments` goes to `create_comment`
        .route("/comments", post(create_comment))
        .route("/comments", get(list_comments))
        .with_state(AppState { db: pool });

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// basic handler that responds with a static string
async fn root() -> &'static str {
    "Hello, World!"
}

// #[axum::debug_handler]
async fn create_comment(
    // this argument tells axum to parse the request body
    // as JSON into a `CreateUser` type
    State(state): State<AppState>,
    Json(payload): Json<CreateCommentPayload>,
) -> (StatusCode, Json<Comment>) {
    // insert your application logic here
    let id = Uuid::new_v4();
    let comment = Comment {
        id,
        author: payload.author,
        content: payload.content,
    };

    sqlx::query("INSERT INTO comments (id, author, content) VALUES (?, ?, ?)")
        .bind(comment.id)
        .bind(&comment.author)
        .bind(&comment.content)
        .execute(&state.db)
        .await
        .unwrap();

    // this will be converted into a JSON response
    // with a status code of `201 Created`
    (StatusCode::CREATED, Json(comment))
}

async fn list_comments(State(state): State<AppState>) -> (StatusCode, Json<Vec<Comment>>) {
    let comments = sqlx::query_as::<_, Comment>("SELECT id, author, content FROM comments")
        .fetch_all(&state.db)
        .await
        .unwrap();

    (StatusCode::OK, Json(comments))
}

// the input to our `create_user` handler
#[derive(Deserialize)]
struct CreateCommentPayload {
    author: String,
    content: String,
}

// the output to our `create_user` handler
#[derive(Serialize, sqlx::FromRow)]
struct Comment {
    id: Uuid,
    author: String,
    content: String,
}
