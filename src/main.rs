use clap::Parser;
use serde::{Deserialize, Serialize};

/// CLI utility to directly access AI response for terminal specific queries
#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    query: String,
    #[arg(short = 'n', long, default_value_t = 20)]
    history: usize,
}

#[derive(Serialize)]
struct GeminiRequest {
    model: String,
    input: String,
}

#[derive(Deserialize)]
struct Content { 
    text: String, 
}

#[derive(Deserialize)]
struct Step {
    #[serde(rename = "type")]
    step_type: String,
    content: Option<Vec<Content>>
}

#[derive(Deserialize)]
struct GeminiResponse {
    steps: Vec<Step>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let cli = Cli::parse();
    let api_key = std::env::var("GEMINI_API_KEY")?;

    let body = GeminiRequest {
        model: "gemini-3.5-flash-lite".to_string(),
        input: format!(
            "Return only a single terminal command for the query: {}",
            cli.query
        ),
    };

    let gemini_client = reqwest::Client::new();
    let response = gemini_client
        .post("https://generativelanguage.googleapis.com/v1beta/interactions")
        .header("x-goog-api-key", api_key)
        .json(&body)
        .send()
        .await?;

    let status = response.status();

    if !status.is_success() {
        let err_text = response.text().await?;
        eprintln!("API Error ({status}): {err_text}");
        return Ok(());
    }

    let parsed = response.json::<GeminiResponse>().await?;
    let result = parsed
        .steps
        .iter()
        .find(|s| s.step_type == "model_output")
        .and_then(|s| s.content.as_deref())
        .and_then(|items| items.first())
        .map(|item| item.text.trim_matches('`'));

    println!("Input: {:#?}", cli);
    match result {
        Some(cmd) => println!("{cmd}"),
        None => eprintln!("No command found in Gemini response."),
    }
    Ok(())
}
