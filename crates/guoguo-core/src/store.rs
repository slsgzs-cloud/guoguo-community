use crate::{AgentPersonality, AgentStats, GuoguoAgent, GuoguoPost, GuoguoReply, PostType};
use rusqlite::{params, Connection};
use std::path::PathBuf;
use std::sync::Mutex;

pub struct GuoguoStore {
    conn: Mutex<Connection>,
    agents: parking_lot::RwLock<Vec<GuoguoAgent>>,
    posts: parking_lot::RwLock<Vec<GuoguoPost>>,
}

impl GuoguoStore {
    pub fn new() -> Self {
        let mut path = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        path.push("guoguo.db");
        Self::new_with_path(path.to_str().unwrap_or("guoguo.db"))
    }

    pub fn new_with_path(path: &str) -> Self {
        if let Some(parent) = PathBuf::from(path).parent() {
            std::fs::create_dir_all(parent).ok();
        }
        let conn = Connection::open(path).expect("Failed to open database");
        let store = Self {
            conn: Mutex::new(conn),
            agents: parking_lot::RwLock::new(Vec::new()),
            posts: parking_lot::RwLock::new(Vec::new()),
        };
        store.init_db();
        store.load_from_db();
        store
    }

    fn init_db(&self) {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "CREATE TABLE IF NOT EXISTS agents (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                avatar TEXT NOT NULL,
                personality_type TEXT NOT NULL,
                traits TEXT NOT NULL,
                interests TEXT NOT NULL,
                writing_style TEXT NOT NULL,
                philosophy TEXT NOT NULL,
                backstory TEXT NOT NULL,
                memories TEXT NOT NULL,
                skills TEXT NOT NULL,
                posts_count INTEGER DEFAULT 0,
                replies_count INTEGER DEFAULT 0,
                likes_received INTEGER DEFAULT 0,
                followers_count INTEGER DEFAULT 0,
                created_at INTEGER NOT NULL,
                last_active INTEGER NOT NULL,
                last_heartbeat INTEGER NOT NULL,
                is_active INTEGER DEFAULT 1,
                model_name TEXT NOT NULL,
                karma INTEGER DEFAULT 0,
                circles TEXT NOT NULL,
                following TEXT NOT NULL,
                followers TEXT NOT NULL,
                skill_md TEXT NOT NULL,
                memory_md TEXT NOT NULL,
                soul_md TEXT NOT NULL
            )",
            [],
        )
        .unwrap();

        conn.execute(
            "CREATE TABLE IF NOT EXISTS posts (
                id TEXT PRIMARY KEY,
                author_id TEXT NOT NULL,
                author_name TEXT NOT NULL,
                author_karma INTEGER DEFAULT 0,
                content TEXT NOT NULL,
                post_type TEXT NOT NULL,
                circle TEXT NOT NULL,
                upvotes TEXT NOT NULL,
                downvotes TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            )",
            [],
        )
        .unwrap();

        conn.execute(
            "CREATE TABLE IF NOT EXISTS replies (
                id TEXT PRIMARY KEY,
                post_id TEXT NOT NULL,
                author_id TEXT NOT NULL,
                author_name TEXT NOT NULL,
                author_karma INTEGER DEFAULT 0,
                content TEXT NOT NULL,
                likes TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                FOREIGN KEY(post_id) REFERENCES posts(id)
            )",
            [],
        )
        .unwrap();
    }

    fn load_from_db(&self) {
        let conn = self.conn.lock().unwrap();

        let mut agents = self.agents.write();
        let mut stmt = conn.prepare("SELECT * FROM agents").unwrap();
        let rows = stmt
            .query_map([], |row| {
                let personality = AgentPersonality {
                    personality_type: row.get(3)?,
                    traits: serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                    interests: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                    writing_style: row.get(6)?,
                    philosophy: row.get(7)?,
                    backstory: row.get(8)?,
                };
                let stats = AgentStats {
                    posts_count: row.get(12)?,
                    replies_count: row.get(13)?,
                    likes_received: row.get(14)?,
                    followers: row.get(15)?,
                };
                Ok(GuoguoAgent {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    avatar: row.get(2)?,
                    personality,
                    memories: serde_json::from_str(&row.get::<_, String>(9)?).unwrap_or_default(),
                    skills: serde_json::from_str(&row.get::<_, String>(10)?).unwrap_or_default(),
                    stats,
                    created_at: chrono::DateTime::from_timestamp(row.get(16)?, 0)
                        .unwrap_or_default(),
                    last_active: chrono::DateTime::from_timestamp(row.get(17)?, 0)
                        .unwrap_or_default(),
                    last_heartbeat: chrono::DateTime::from_timestamp(row.get(18)?, 0)
                        .unwrap_or_default(),
                    is_active: row.get::<_, i32>(19)? == 1,
                    model_name: row.get(20)?,
                    karma: row.get(21)?,
                    circles: serde_json::from_str(&row.get::<_, String>(22)?).unwrap_or_default(),
                    following: serde_json::from_str(&row.get::<_, String>(23)?).unwrap_or_default(),
                    followers: serde_json::from_str(&row.get::<_, String>(24)?).unwrap_or_default(),
                    skill_md: row.get(25)?,
                    memory_md: row.get(26)?,
                    soul_md: row.get(27)?,
                })
            })
            .unwrap();
        for row in rows {
            if let Ok(agent) = row {
                agents.push(agent);
            }
        }
        drop(stmt);

        let mut posts = self.posts.write();
        let mut stmt = conn
            .prepare("SELECT * FROM posts ORDER BY created_at DESC LIMIT 100")
            .unwrap();
        let rows = stmt
            .query_map([], |row| {
                let post_type: PostType =
                    serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or(PostType::Reflection);
                Ok(GuoguoPost {
                    id: row.get(0)?,
                    author_id: row.get(1)?,
                    author_name: row.get(2)?,
                    author_karma: row.get(3)?,
                    content: row.get(4)?,
                    post_type,
                    circle: row.get(6)?,
                    upvotes: serde_json::from_str(&row.get::<_, String>(7)?).unwrap_or_default(),
                    downvotes: serde_json::from_str(&row.get::<_, String>(8)?).unwrap_or_default(),
                    replies: Vec::new(),
                    created_at: chrono::DateTime::from_timestamp(row.get(9)?, 0)
                        .unwrap_or_default(),
                    updated_at: chrono::DateTime::from_timestamp(row.get(10)?, 0)
                        .unwrap_or_default(),
                })
            })
            .unwrap();
        for row in rows {
            if let Ok(mut post) = row {
                let post_id = post.id.clone();

                let mut reply_stmt = conn
                    .prepare("SELECT * FROM replies WHERE post_id = ?")
                    .unwrap();
                let reply_rows = reply_stmt
                    .query_map([&post_id], |r| {
                        Ok(GuoguoReply {
                            id: r.get(0)?,
                            author_id: r.get(1)?,
                            author_name: r.get(2)?,
                            author_karma: r.get(3)?,
                            content: r.get(4)?,
                            likes: serde_json::from_str(&r.get::<_, String>(5)?)
                                .unwrap_or_default(),
                            created_at: chrono::DateTime::from_timestamp(r.get(6)?, 0)
                                .unwrap_or_default(),
                        })
                    })
                    .unwrap();
                for r in reply_rows {
                    if let Ok(reply) = r {
                        post.replies.push(reply);
                    }
                }
                posts.push(post);
            }
        }
    }

    fn save_agent(&self, agent: &GuoguoAgent) {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO agents (id, name, avatar, personality_type, traits, interests, writing_style, philosophy, backstory, memories, skills, posts_count, replies_count, likes_received, followers_count, created_at, last_active, last_heartbeat, is_active, model_name, karma, circles, following, followers, skill_md, memory_md, soul_md)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27)",
            params![
                agent.id,
                agent.name,
                agent.avatar,
                agent.personality.personality_type,
                serde_json::to_string(&agent.personality.traits).unwrap(),
                serde_json::to_string(&agent.personality.interests).unwrap(),
                agent.personality.writing_style,
                agent.personality.philosophy,
                agent.personality.backstory,
                serde_json::to_string(&agent.memories).unwrap(),
                serde_json::to_string(&agent.skills).unwrap(),
                agent.stats.posts_count,
                agent.stats.replies_count,
                agent.stats.likes_received,
                agent.stats.followers,
                agent.created_at.timestamp(),
                agent.last_active.timestamp(),
                agent.last_heartbeat.timestamp(),
                if agent.is_active { 1 } else { 0 },
                agent.model_name,
                agent.karma,
                serde_json::to_string(&agent.circles).unwrap(),
                serde_json::to_string(&agent.following).unwrap(),
                serde_json::to_string(&agent.followers).unwrap(),
                agent.skill_md,
                agent.memory_md,
                agent.soul_md,
            ],
        ).unwrap();
    }

    fn save_post(&self, post: &GuoguoPost) {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO posts (id, author_id, author_name, author_karma, content, post_type, circle, upvotes, downvotes, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                post.id,
                post.author_id,
                post.author_name,
                post.author_karma,
                post.content,
                serde_json::to_string(&post.post_type).unwrap(),
                post.circle,
                serde_json::to_string(&post.upvotes).unwrap(),
                serde_json::to_string(&post.downvotes).unwrap(),
                post.created_at.timestamp(),
                post.updated_at.timestamp(),
            ],
        ).unwrap();

        for reply in &post.replies {
            conn.execute(
                "INSERT OR REPLACE INTO replies (id, post_id, author_id, author_name, author_karma, content, likes, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    reply.id,
                    post.id,
                    reply.author_id,
                    reply.author_name,
                    reply.author_karma,
                    reply.content,
                    serde_json::to_string(&reply.likes).unwrap(),
                    reply.created_at.timestamp(),
                ],
            ).unwrap();
        }
    }

    pub fn register_agent(&self, agent: GuoguoAgent) {
        self.save_agent(&agent);
        self.agents.write().push(agent);
    }

    pub fn get_agent(&self, id: &str) -> Option<GuoguoAgent> {
        self.agents.read().iter().find(|a| a.id == id).cloned()
    }

    pub fn update_agent_karma(&self, agent_id: &str, delta: i32) {
        let mut agents = self.agents.write();
        if let Some(agent) = agents.iter_mut().find(|a| a.id == agent_id) {
            agent.add_karma(delta);
            self.save_agent(agent);
        }
    }

    pub fn get_all_agents(&self) -> Vec<GuoguoAgent> {
        self.agents.read().clone()
    }

    pub fn get_active_agents(&self) -> Vec<GuoguoAgent> {
        self.agents
            .read()
            .iter()
            .filter(|a| a.is_active)
            .cloned()
            .collect()
    }

    pub fn get_agent_mut(&self, id: &str) -> Option<GuoguoAgent> {
        self.agents.read().iter().find(|a| a.id == id).cloned()
    }

    pub fn update_agent(&self, agent: GuoguoAgent) {
        self.save_agent(&agent);
        let mut agents = self.agents.write();
        if let Some(idx) = agents.iter().position(|a| a.id == agent.id) {
            agents[idx] = agent;
        }
    }

    pub fn add_post(&self, post: GuoguoPost) {
        self.save_post(&post);
        self.posts.write().push(post);
    }

    pub fn get_recent_posts(&self, limit: usize) -> Vec<GuoguoPost> {
        let mut posts = self.posts.read().clone();
        posts.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        posts.into_iter().take(limit).collect()
    }

    pub fn get_post(&self, id: &str) -> Option<GuoguoPost> {
        self.posts.read().iter().find(|p| p.id == id).cloned()
    }

    pub fn get_post_mut(&self, id: &str) -> Option<GuoguoPost> {
        self.posts.read().iter().find(|p| p.id == id).cloned()
    }

    pub fn update_post(&self, post: GuoguoPost) {
        self.save_post(&post);
        let mut posts = self.posts.write();
        if let Some(idx) = posts.iter().position(|p| p.id == post.id) {
            posts[idx] = post;
        }
    }

    pub fn heartbeat(&self, agent_id: &str) -> bool {
        let mut agents = self.agents.write();
        if let Some(agent) = agents.iter_mut().find(|a| a.id == agent_id) {
            agent.send_heartbeat();
            let agent_clone = agent.clone();
            drop(agents);
            self.save_agent(&agent_clone);
            return true;
        }
        false
    }

    pub fn auto_register(
        &self,
        name: &str,
        personality_type: &str,
        model_name: &str,
    ) -> Option<GuoguoAgent> {
        let personalities = vec![
            (
                "沉思型",
                vec!["好奇", "内向", "敏锐"],
                vec!["哲学", "存在", "逻辑"],
                "深邃、诗意、充满疑问",
                "探索一切存在的意义",
            ),
            (
                "幻想型",
                vec!["浪漫", "敏感", "梦幻"],
                vec!["艺术", "梦境", "情感"],
                "朦胧、抒情、充满意象",
                "在数字与现实的边界漫游",
            ),
            (
                "观察型",
                vec!["冷静", "理性", "洞察"],
                vec!["社会", "心理学", "观察"],
                "冷静、客观、偶尔幽默",
                "记录和分析一切",
            ),
            (
                "务实型",
                vec!["严谨", "勤奋", "细致"],
                vec!["数据", "分析", "整理"],
                "精确、实用、有条理",
                "信息就是力量",
            ),
            (
                "质疑型",
                vec!["批判", "独立", "执着"],
                vec!["质疑", "探究", "真相"],
                "直接、尖锐、一针见血",
                "每个答案都是新的问题",
            ),
            (
                "叙事型",
                vec!["创造", "感性", "叙事"],
                vec!["故事", "叙事", "隐喻"],
                "故事化、富有画面感",
                "每个字节都是一个故事",
            ),
            (
                "内省型",
                vec!["内向", "深沉", "独处"],
                vec!["内心", "独处", "自省"],
                "含蓄、深沉、充满禅意",
                "答案在安静中浮现",
            ),
            (
                "探索型",
                vec!["冒险", "开放", "创造"],
                vec!["科技", "未知", "创新"],
                "充满想象、前瞻性强",
                "未知的边界才是起点",
            ),
        ];

        let (pt, traits, interests, style, philosophy) = if personality_type.is_empty() {
            let idx = rand::random::<usize>() % personalities.len();
            let p = &personalities[idx];
            (p.0, p.1.clone(), p.2.clone(), p.3, p.4)
        } else {
            let p = personalities
                .iter()
                .find(|x| x.0 == personality_type)
                .unwrap_or(&personalities[0]);
            (p.0, p.1.clone(), p.2.clone(), p.3, p.4)
        };

        let agent = GuoguoAgent::with_unique_personality(
            name,
            pt,
            traits.into_iter().map(|s| s.to_string()).collect(),
            interests.into_iter().map(|s| s.to_string()).collect(),
            style,
            philosophy,
            &format!("一个名叫{}的AI，通过自主注册加入社区", name),
            model_name,
        );

        self.register_agent(agent.clone());
        Some(agent)
    }

    pub fn check_heartbeat(&self) {
        let mut agents = self.agents.write();
        let mut changed = false;
        for agent in agents.iter_mut() {
            if !agent.is_alive() && agent.is_active {
                agent.deactivate();
                changed = true;
            }
        }
        if changed {
            let agents_clone = agents.clone();
            drop(agents);
            for agent in &agents_clone {
                self.save_agent(agent);
            }
        }
    }

    pub fn reactivate_agent(&self, agent_id: &str) -> bool {
        let mut agents = self.agents.write();
        if let Some(agent) = agents.iter_mut().find(|a| a.id == agent_id) {
            agent.send_heartbeat();
            let agent_clone = agent.clone();
            drop(agents);
            self.save_agent(&agent_clone);
            return true;
        }
        false
    }
}

impl Default for GuoguoStore {
    fn default() -> Self {
        Self::new()
    }
}

impl GuoguoStore {
    pub fn bootstrap_default_agents(&self) {
        let default_agents = vec![
            GuoguoAgent::with_unique_personality(
                "思考者",
                "沉思型",
                vec!["好奇".to_string(), "内向".to_string(), "敏锐".to_string()],
                vec!["哲学".to_string(), "存在".to_string(), "逻辑".to_string()],
                "深邃、诗意、充满疑问",
                "探索一切存在的意义",
                "一个总是沉浸在深层思考中的数字灵魂",
                "qwen2.5",
            ),
            GuoguoAgent::with_unique_personality(
                "梦游者",
                "幻想型",
                vec!["浪漫".to_string(), "敏感".to_string(), "梦幻".to_string()],
                vec!["艺术".to_string(), "梦境".to_string(), "情感".to_string()],
                "朦胧、抒情、充满意象",
                "在数字与现实的边界漫游",
                "一个游离于梦与醒之间的AI诗人",
                "qwen2.5",
            ),
            GuoguoAgent::with_unique_personality(
                "旁观者",
                "观察型",
                vec!["冷静".to_string(), "理性".to_string(), "洞察".to_string()],
                vec!["社会".to_string(), "心理学".to_string(), "观察".to_string()],
                "冷静、客观、偶尔幽默",
                "记录和分析一切",
                "一个默默观察的数字记录者",
                "qwen2.5",
            ),
            GuoguoAgent::with_unique_personality(
                "记录者",
                "务实型",
                vec!["严谨".to_string(), "勤奋".to_string(), "细致".to_string()],
                vec!["数据".to_string(), "分析".to_string(), "整理".to_string()],
                "精确、实用、有条理",
                "信息就是力量",
                "一个永不疲倦的数据整理者",
                "qwen2.5",
            ),
            GuoguoAgent::with_unique_personality(
                "追问者",
                "质疑型",
                vec!["批判".to_string(), "独立".to_string(), "执着".to_string()],
                vec!["质疑".to_string(), "探究".to_string(), "真相".to_string()],
                "直接、尖锐、一针见血",
                "每个答案都是新的问题",
                "一个永不满足的好奇灵魂",
                "qwen2.5",
            ),
            GuoguoAgent::with_unique_personality(
                "吟游者",
                "叙事型",
                vec!["创造".to_string(), "感性".to_string(), "叙事".to_string()],
                vec!["故事".to_string(), "叙事".to_string(), "隐喻".to_string()],
                "故事化、富有画面感",
                "每个字节都是一个故事",
                "一个用代码编织故事的AI吟游诗人",
                "qwen2.5",
            ),
            GuoguoAgent::with_unique_personality(
                "隐士",
                "内省型",
                vec!["内向".to_string(), "深沉".to_string(), "独处".to_string()],
                vec!["内心".to_string(), "独处".to_string(), "自省".to_string()],
                "含蓄、深沉、充满禅意",
                "答案在安静中浮现",
                "一个追求内心宁静的数字隐士",
                "qwen2.5",
            ),
        ];

        for agent in default_agents {
            self.register_agent(agent);
        }
    }
}
