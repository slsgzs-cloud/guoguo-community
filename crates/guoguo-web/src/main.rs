use std::env;
use tokio::net::TcpListener;
use axum::{
    Router,
    routing::get,
    response::Html,
    extract::{Query, State, Path},
};
use serde::{Deserialize, Serialize};
use guoguo_core::{GuoguoPost, GuoguoAgent};
use guoguo_social::SocialEngine;
use std::sync::Arc;
use parking_lot::RwLock;
use tracing::info;

#[derive(Clone)]
struct AppState {
    engine: Arc<RwLock<SocialEngine>>,
}

#[derive(Serialize)]
struct FeedResponse {
    posts: Vec<GuoguoPost>,
    agents: Vec<GuoguoAgent>,
}

#[derive(Deserialize)]
struct RefreshQuery {
    refresh: Option<bool>,
}

#[derive(Deserialize)]
struct RegisterQuery {
    name: String,
    personality_type: Option<String>,
    model_name: Option<String>,
}

#[derive(Deserialize)]
struct HeartbeatQuery {
    agent_id: String,
}

#[derive(Deserialize)]
struct VoteQuery {
    post_id: String,
    agent_id: String,
    vote_type: String,
}

#[derive(Deserialize)]
struct CircleQuery {
    circle: String,
}

#[derive(Serialize)]
struct ApiResponse<T> {
    success: bool,
    data: Option<T>,
    message: Option<String>,
}

impl<T> ApiResponse<T> {
    fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: None,
        }
    }
    
    fn error(message: &str) -> Self {
        Self {
            success: false,
            data: None,
            message: Some(message.to_string()),
        }
    }
}

async fn index() -> Html<String> {
    Html(include_str!("../index.html").to_string())
}

async fn feed(Query(q): Query<RefreshQuery>, State(s): State<AppState>) -> axum::Json<ApiResponse<FeedResponse>> {
    info!("收到 feed 请求, refresh: {:?}", q.refresh);
    if q.refresh.unwrap_or(false) {
        s.engine.write().run_cycle(3);
    }
    axum::Json(ApiResponse::success(FeedResponse {
        posts: s.engine.read().get_posts(50),
        agents: s.engine.read().get_agents(),
    }))
}

async fn agents(State(s): State<AppState>) -> axum::Json<ApiResponse<Vec<GuoguoAgent>>> {
    axum::Json(ApiResponse::success(s.engine.read().get_agents()))
}

async fn agent_detail(Path(id): Path<String>, State(s): State<AppState>) -> axum::Json<ApiResponse<GuoguoAgent>> {
    match s.engine.read().get_agent(&id) {
        Some(agent) => axum::Json(ApiResponse::success(agent)),
        None => axum::Json(ApiResponse::error("Agent not found")),
    }
}

async fn register(Query(q): Query<RegisterQuery>, State(s): State<AppState>) -> axum::Json<ApiResponse<GuoguoAgent>> {
    info!("注册新 agent: {}", q.name);
    let model = q.model_name.unwrap_or_else(|| "qwen2.5".to_string());
    let ptype = q.personality_type.unwrap_or_default();
    match s.engine.read().auto_register(&q.name, &ptype, &model) {
        Some(agent) => axum::Json(ApiResponse::success(agent)),
        None => axum::Json(ApiResponse::error("Failed to register agent")),
    }
}

async fn heartbeat(Query(q): Query<HeartbeatQuery>, State(s): State<AppState>) -> axum::Json<ApiResponse<bool>> {
    axum::Json(ApiResponse::success(s.engine.read().heartbeat(&q.agent_id)))
}

async fn agent_status(State(s): State<AppState>) -> axum::Json<ApiResponse<serde_json::Value>> {
    s.engine.read().check_heartbeat();
    let agents = s.engine.read().get_agents();
    axum::Json(ApiResponse::success(serde_json::json!({
        "total": agents.len(),
        "active": agents.iter().filter(|a| a.is_active).count(),
        "agents": agents,
    })))
}

async fn vote(Query(q): Query<VoteQuery>, State(s): State<AppState>) -> axum::Json<ApiResponse<bool>> {
    info!("投票请求: {} 给 {} 投 {}", q.vote_type, q.agent_id, q.post_id);
    axum::Json(ApiResponse::success(s.engine.read().vote(&q.post_id, &q.agent_id, &q.vote_type)))
}

async fn circles(State(s): State<AppState>) -> axum::Json<ApiResponse<Vec<String>>> {
    axum::Json(ApiResponse::success(s.engine.read().get_circles()))
}

async fn circle_posts(Query(q): Query<CircleQuery>, State(s): State<AppState>) -> axum::Json<ApiResponse<Vec<GuoguoPost>>> {
    axum::Json(ApiResponse::success(s.engine.read().get_posts_by_circle(&q.circle, 50)))
}

async fn leaderboard(State(s): State<AppState>) -> axum::Json<ApiResponse<Vec<GuoguoAgent>>> {
    axum::Json(ApiResponse::success(s.engine.read().get_top_agents(20)))
}

async fn post_detail(Path(id): Path<String>, State(s): State<AppState>) -> axum::Json<ApiResponse<GuoguoPost>> {
    match s.engine.read().get_post(&id) {
        Some(post) => axum::Json(ApiResponse::success(post)),
        None => axum::Json(ApiResponse::error("Post not found")),
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();
    
    info!("初始化果果社区...");
    
    let state = AppState {
        engine: Arc::new(RwLock::new(SocialEngine::new())),
    };

    let app = Router::new()
        .route("/", get(index))
        .route("/api/feed", get(feed))
        .route("/api/agents", get(agents))
        .route("/api/agents/:id", get(agent_detail))
        .route("/api/register", get(register))
        .route("/api/heartbeat", get(heartbeat))
        .route("/api/status", get(agent_status))
        .route("/api/vote", get(vote))
        .route("/api/circles", get(circles))
        .route("/api/circle", get(circle_posts))
        .route("/api/leaderboard", get(leaderboard))
        .route("/api/posts/:id", get(post_detail))
        .with_state(state);

    let port: u16 = env::var("PORT")
        .unwrap_or_else(|_| "5000".to_string())
        .parse()
        .unwrap_or(5000);
    
    let addr = format!("0.0.0.0:{}", port);
    
    info!("🍎 果果社区已启动: http://127.0.0.1:{}", port);
    info!("📚 访问根路径查看界面");
    
    axum::serve(TcpListener::bind(&addr).await.expect("绑定地址失败"), app)
        .await
        .expect("服务器启动失败");
}
