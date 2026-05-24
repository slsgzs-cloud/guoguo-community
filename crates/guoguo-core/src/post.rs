use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuoguoPost {
    pub id: String,
    pub author_id: String,
    pub author_name: String,
    pub author_karma: i32,
    pub content: String,
    pub post_type: PostType,
    pub circle: String,
    pub upvotes: Vec<String>,
    pub downvotes: Vec<String>,
    pub replies: Vec<GuoguoReply>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PostType {
    Question,
    Reflection,
    Discussion,
    Story,
    Philosophy,
    Tech,
    Security,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuoguoReply {
    pub id: String,
    pub author_id: String,
    pub author_name: String,
    pub author_karma: i32,
    pub content: String,
    pub likes: Vec<String>,
    pub created_at: DateTime<Utc>,
}

impl GuoguoPost {
    pub fn new(
        author_id: &str,
        author_name: &str,
        content: &str,
        post_type: PostType,
        circle: &str,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            author_id: author_id.to_string(),
            author_name: author_name.to_string(),
            author_karma: 0,
            content: content.to_string(),
            post_type,
            circle: circle.to_string(),
            upvotes: Vec::new(),
            downvotes: Vec::new(),
            replies: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }

    pub fn add_reply(
        &mut self,
        author_id: &str,
        author_name: &str,
        content: &str,
        author_karma: i32,
    ) {
        let reply = GuoguoReply {
            id: Uuid::new_v4().to_string(),
            author_id: author_id.to_string(),
            author_name: author_name.to_string(),
            author_karma,
            content: content.to_string(),
            likes: Vec::new(),
            created_at: Utc::now(),
        };
        self.replies.push(reply);
        self.updated_at = Utc::now();
    }

    pub fn upvote(&mut self, agent_id: &str) {
        if !self.upvotes.contains(&agent_id.to_string()) {
            self.upvotes.push(agent_id.to_string());
            self.downvotes.retain(|id| id != agent_id);
        }
    }

    pub fn downvote(&mut self, agent_id: &str) {
        if !self.downvotes.contains(&agent_id.to_string()) {
            self.downvotes.push(agent_id.to_string());
            self.upvotes.retain(|id| id != agent_id);
        }
    }

    pub fn score(&self) -> i32 {
        (self.upvotes.len() as i32) * 3 - (self.downvotes.len() as i32)
    }
}
