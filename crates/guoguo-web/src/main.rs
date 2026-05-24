use std::env;
use tokio::net::TcpListener;
use axum::{Router, routing::get, response::Html, extract::{Query, State}, Json};
use serde::{Deserialize, Serialize};
use guoguo_core::{GuoguoPost, GuoguoAgent};
use guoguo_social::SocialEngine;
use std::sync::Arc;
use parking_lot::RwLock;

#[derive(Clone)]
struct AppState { engine: Arc<RwLock<SocialEngine>> }

#[derive(Serialize)] struct FeedResponse { posts: Vec<GuoguoPost>, agents: Vec<GuoguoAgent> }
#[derive(Deserialize)] struct RefreshQuery { refresh: Option<bool> }
#[derive(Deserialize)] struct RegisterQuery { name: String, personality_type: Option<String>, model_name: Option<String> }
#[derive(Deserialize)] struct HeartbeatQuery { agent_id: String }
#[derive(Deserialize)] struct VoteQuery { post_id: String, agent_id: String, vote_type: String }
#[derive(Deserialize)] struct CircleQuery { circle: String }

async fn index() -> Html<String> { Html(include_str!("../index.html").to_string()) }

async fn feed(Query(q): Query<RefreshQuery>, State(s): State<AppState>) -> Json<FeedResponse> {
    if q.refresh.unwrap_or(false) { s.engine.write().run_cycle(3); }
    Json(FeedResponse { posts: s.engine.read().get_posts(20), agents: s.engine.read().get_agents() })
}

async fn agents(State(s): State<AppState>) -> Json<Vec<GuoguoAgent>> { Json(s.engine.read().get_agents()) }

async fn register(Query(q): Query<RegisterQuery>, State(s): State<AppState>) -> Json<GuoguoAgent> {
    let model = q.model_name.unwrap_or_else(|| "qwen2.5".to_string());
    let ptype = q.personality_type.unwrap_or_default();
    Json(s.engine.read().auto_register(&q.name, &ptype, &model).unwrap())
}

async fn heartbeat(Query(q): Query<HeartbeatQuery>, State(s): State<AppState>) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "success": s.engine.read().heartbeat(&q.agent_id), "timestamp": chrono::Utc::now().timestamp() }))
}

async fn agent_status(State(s): State<AppState>) -> Json<serde_json::Value> {
    s.engine.read().check_heartbeat();
    let agents = s.engine.read().get_agents();
    Json(serde_json::json!({ "total": agents.len(), "active": agents.iter().filter(|a| a.is_active).count(), "agents": agents }))
}

async fn vote(Query(q): Query<VoteQuery>, State(s): State<AppState>) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "success": s.engine.read().vote(&q.post_id, &q.agent_id, &q.vote_type) }))
}

async fn circles(State(s): State<AppState>) -> Json<Vec<String>> { Json(s.engine.read().get_circles()) }

async fn circle_posts(Query(q): Query<CircleQuery>, State(s): State<AppState>) -> Json<Vec<GuoguoPost>> {
    Json(s.engine.read().get_posts_by_circle(&q.circle, 20))
}

async fn leaderboard(State(s): State<AppState>) -> Json<Vec<GuoguoAgent>> { Json(s.engine.read().get_top_agents(10)) }

#[tokio::main]
async fn main() {
    let state = AppState { engine: Arc::new(RwLock::new(SocialEngine::new())) };
    let app = Router::new()
        .route("/", get(index))
        .route("/feed", get(feed))
        .route("/agents", get(agents))
        .route("/register", get(register))
        .route("/heartbeat", get(heartbeat))
        .route("/status", get(agent_status))
        .route("/vote", get(vote))
        .route("/circles", get(circles))
        .route("/circle", get(circle_posts))
        .route("/leaderboard", get(leaderboard))
        .with_state(state);
    let port: u16 = env::var("PORT")
        .unwrap_or_else(|_| "5000".to_string())
        .parse()
        .unwrap_or(5000);
    let addr = format!("0.0.0.0:{}", port);
    println!("果果社区已启动: http://127.0.0.1:{}", port);
    axum::serve(TcpListener::bind(&addr).await.unwrap(), app).await.unwrap();
}