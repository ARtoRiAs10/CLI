use std::{env, error::Error};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct RequestBody {
    model:    String,
    messages: Vec<Message>,
}

#[derive(Serialize, Deserialize)]
struct Message {
    role:    String,
    content: String,
}

#[derive(Deserialize)]
struct ResponseBody {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

pub fn ask_assistant(prompt: &str, model: &str) -> Result<String, Box<dyn Error>> {
    let api_key = env::var("OPENROUTER_API_KEY")
        .map_err(|_| "OPENROUTER_API_KEY environment variable is not set")?;

    let client = Client::new();
    let body = RequestBody {
        model:    model.to_owned(),
        messages: vec![Message { role: "user".into(), content: prompt.into() }],
    };

    let resp = client
        .post("https://openrouter.ai/api/v1/chat/completions")
        .bearer_auth(&api_key)
        .header("HTTP-Referer", "https://github.com/yourorg/devkit-cli")
        .json(&body)
        .send()?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().unwrap_or_default();
        return Err(format!("API error {status}: {text}").into());
    }

    let data: ResponseBody = resp.json()?;
    data.choices
        .into_iter()
        .next()
        .map(|c| c.message.content)
        .ok_or_else(|| "No choices returned from model".into())
}
