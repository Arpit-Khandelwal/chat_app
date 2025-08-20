// We make everything public (`pub`) so that other files (like main.rs) can use them.
use serde::{Deserialize, Serialize};

// --- Data Structures for the API Request ---
#[derive(Serialize, Clone)] // Add Clone to allow easy copying of messages
pub struct Message<'a> {
    pub role: &'a str,
    pub content: &'a str,
}

#[derive(Serialize)]
pub struct GroqRequest<'a> {
    pub model: &'a str,
    pub messages: &'a [Message<'a>], // Borrow a slice of messages instead of owning a Vec
}

// --- Data Structures for the API Response ---
#[derive(Deserialize, Debug)]
pub struct GroqResponse {
    pub choices: Vec<Choice>,
}

#[derive(Deserialize, Debug)]
pub struct Choice {
    pub message: ResponseMessage,
}

#[derive(Deserialize, Debug)]
pub struct ResponseMessage {
    pub role: String,
    pub content: String,
}

// --- The Public API Call Function ---
pub async fn call_groq_api(
    api_key: &str,
    messages: &[Message<'_>],
) -> Result<String, Box<dyn std::error::Error>> {
    let api_url = "https://api.groq.com/openai/v1/chat/completions";

    let request_payload = GroqRequest {
        model: "llama3-8b-8192",
        messages,
    };

    let client = reqwest::Client::new();

    let response = client
        .post(api_url)
        .bearer_auth(api_key)
        .header("Content-Type", "application/json")
        .json(&request_payload)
        .send()
        .await?;

    if response.status().is_success() {
        let groq_response = response.json::<GroqResponse>().await?;
        if let Some(choice) = groq_response.choices.into_iter().next() {
            Ok(choice.message.content)
        } else {
            Err("No choices returned from the API.".into())
        }
    } else {
        let status = response.status();
        let error_body = response.text().await?;
        Err(format!("Error: {} - {}", status, error_body).into())
    }
}

