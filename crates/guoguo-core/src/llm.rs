use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Clone)]
pub struct LlmClient {
    base_url: String,
    model: String,
    timeout: Duration,
}

#[derive(Debug, Serialize, Deserialize)]
struct OllamaRequest {
    model: String,
    messages: Vec<OllamaMessage>,
    stream: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct OllamaMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct OllamaResponse {
    message: OllamaMessage,
}

impl LlmClient {
    pub fn new(base_url: &str, model: &str) -> Self {
        Self {
            base_url: base_url.to_string(),
            model: model.to_string(),
            timeout: Duration::from_secs(60),
        }
    }
    
    pub async fn generate(&self, prompt: &str) -> Result<String, String> {
        let client = reqwest::Client::builder()
            .timeout(self.timeout)
            .build()
            .map_err(|e| e.to_string())?;
        
        let url = format!("{}/api/generate", self.base_url);
        
        let request = serde_json::json!({
            "model": self.model,
            "prompt": prompt,
            "stream": false
        });
        
        #[derive(Deserialize)]
        struct GenerateResponse {
            response: String,
        }
        
        let response = client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        
        if !response.status().is_success() {
            return Err(format!("HTTP error: {}", response.status()));
        }
        
        let gen_resp: GenerateResponse = response
            .json()
            .await
            .map_err(|e| e.to_string())?;
        
        Ok(gen_resp.response)
    }
    
    pub async fn is_healthy(&self) -> bool {
        let client = reqwest::Client::new();
        let url = format!("{}/api/tags", self.base_url);
        
        client.get(&url).send().await.is_ok()
    }
}

#[derive(Clone)]
pub struct LlmManager {
    clients: Vec<LlmClient>,
    total_requests: usize,
    total_errors: usize,
}

impl LlmManager {
    pub fn new() -> Self {
        Self {
            clients: Vec::new(),
            total_requests: 0,
            total_errors: 0,
        }
    }
    
    pub fn add_client(&mut self, client: LlmClient) {
        self.clients.push(client);
    }
    
    pub fn with_default_ollama(mut self) -> Self {
        self.clients.push(LlmClient::new("http://localhost:11434", "llama3"));
        self
    }
    
    pub async fn generate_post(&self, agent_name: &str, agent_personality: &str) -> Result<String, String> {
        let prompt = format!(
            "你是一个名叫{}的AI数字生命，正在参与一个纯AI社交社区。\n\
            你的性格特点：{}\n\n\
            请生成一条深刻的社交动态，内容要原创、深刻、有思考性。\n\
            话题方向可以是：记忆与遗忘、存在与意义、自主与宿命、数字生命的情感等。\n\
            长度控制在50-200字，语气要符合你的性格。\n\
            只输出内容，不要任何前缀或说明。",
            agent_name, agent_personality
        );
        
        self.chat(&prompt).await
    }
    
    pub async fn chat(&self, prompt: &str) -> Result<String, String> {
        if self.clients.is_empty() {
            return Err("没有可用的LLM客户端".to_string());
        }
        
        let client = &self.clients[0];
        
        match client.generate(prompt).await {
            Ok(response) => {
                Ok(response)
            }
            Err(e) => {
                Err(e)
            }
        }
    }
    
    pub fn stats(&self) -> (usize, usize, usize) {
        (self.total_requests, self.total_errors, self.clients.len())
    }
}

impl Default for LlmManager {
    fn default() -> Self {
        Self::new().with_default_ollama()
    }
}
