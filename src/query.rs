use crate::index::IndexTemplate;
use actix_web::{HttpResponse, Responder, web};
use askama::Template;
use reqwest::Client;
use serde::{Deserialize, Serialize};

// Chat Completions API structures
#[derive(Serialize, Deserialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    temperature: f32,
    max_tokens: u32,
    top_p: f32,
}

#[derive(Serialize, Deserialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: ResponseMessage,
}

#[derive(Debug, Deserialize)]
struct ResponseMessage {
    content: String,
}

#[derive(Deserialize)]
pub struct LLMFormInput {
    prompt: String,
}

// Modular function to create chat request
fn create_chat_request(prompt: &str, model: &str) -> ChatRequest {
    ChatRequest {
        model: model.to_string(),
        messages: vec![ChatMessage {
            role: "user".to_string(),
            content: prompt.to_string(),
        }],
        temperature: 0.7,
        max_tokens: 1024,
        top_p: 0.95,
    }
}

// Modular function to call OpenAI API
async fn call_openai_api(
    request: &ChatRequest,
    api_key: &str,
) -> Result<ChatResponse, Box<dyn std::error::Error>> {
    let client = Client::new();
    let res = client
        .post(
            std::env::var("LLM_API_URL")
                .unwrap_or_else(|_| "https://api.openai.com/v1/chat/completions".to_string()),
        )
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(request)
        .send()
        .await?;

    let status = res.status();
    println!("Status: {}", status);

    if !status.is_success() {
        let error_text = res.text().await?;
        println!("Error response: {}", error_text);
        return Err(format!("API call failed with status: {}", status).into());
    }

    let parsed: ChatResponse = res.json().await?;
    println!("Response: {:?}", parsed);
    Ok(parsed)
}

// Modular function to extract response text
fn extract_response_text(response: &ChatResponse) -> String {
    if let Some(choice) = response.choices.first() {
        choice.message.content.clone()
    } else {
        "No response from API".to_string()
    }
}

pub async fn query_openai(form: web::Form<LLMFormInput>) -> impl Responder {
    let user_prompt = &form.prompt;
    println!("User prompt: {}", user_prompt);

    // Load configuration from environment variables
    let model = std::env::var("LLM_MODEL").unwrap_or_else(|_| "gpt-4".to_string());
    let api_key = match std::env::var("LLM_API_KEY") {
        Ok(key) => key,
        Err(_) => {
            return HttpResponse::InternalServerError().body("API key not configured");
        }
    };

    // Create request using modular function
    let request = create_chat_request(user_prompt, &model);

    // Call API using modular function
    let response_text = match call_openai_api(&request, &api_key).await {
        Ok(response) => extract_response_text(&response),
        Err(e) => {
            println!("Error calling OpenAI API: {}", e);
            format!("Error: {}", e)
        }
    };

    // Render template
    let template = IndexTemplate {
        response: response_text,
    };

    match template.render() {
        Ok(rendered) => HttpResponse::Ok()
            .content_type("text/html; charset=utf-8")
            .body(rendered),
        Err(e) => {
            println!("Template render error: {}", e);
            HttpResponse::InternalServerError().body("Template rendering failed")
        }
    }
}
