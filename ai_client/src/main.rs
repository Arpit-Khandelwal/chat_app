use serde::{Deserialize, Serialize};
use std::env;

#[derive(Serialize)]
struct GroqRequest<'a> {
    model: &'a str,
    messages: Vec<Message<'a>>,
}

#[derive(Serialize)]
struct Message<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Deserialize, Debug)]
struct GroqResponse {
    id: String,
    object: String,
    created: i64,
    model: String,
    choices: Vec<Choice>,
}

#[derive(Deserialize, Debug)]
struct Choice {
    index: i32,
    message: ResponseMessage,
    finish_reason: String,
}

#[derive(Deserialize, Debug)]
struct ResponseMessage {
    role: String,
    content: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Hello, world!");
    let api_key = env::var("GROQ_API_KEY").expect("groq api key not set in env");
    let api_url = "https://api.groq.com/openai/v1/chat/completions";

    let req_payload = GroqRequest {
        model: "deepseek-r1-distill-llama-70b",
        messages: vec![
            Message {
                role: "system",
                content: "Keep th user engaged, act like a friend, assume user is texting with you",
            },
            Message {
                role: "user",
                content: "hey whatsup",
            },
        ],
    };

    let client = reqwest::Client::new();
    println!("sending prompt to groq");

    let response = client
        .post(api_url)
        .bearer_auth(api_key)
        .header("Content-Type", "application/json") // <-- Added required header
        .json(&req_payload)
        .send()
        .await?;

    if response.status().is_success() {
        let groq_response = response.json::<GroqResponse>().await?;

        // Extract the assistant's message from the first choice.
        if let Some(choice) = groq_response.choices.get(0) {
            println!("\n--- AI Response ---");
            println!("{}", choice.message.content);
            println!("-------------------");
        } else {
            println!("No choices returned from the API.");
        }
    } else {
        // If the API returned an error, print the status and the error body.
        let status = response.status();
        let error_body = response.text().await?;
        println!("Error: {} - {}", status, error_body);
    }
    Ok(())
}
