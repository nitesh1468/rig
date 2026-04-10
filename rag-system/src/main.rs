#![allow(unused)]

use std::cell::RefCell;
use std::cmp::*;
use std::collections::*;
use std::rc::Rc;

use dotenvy::dotenv;
use futures::StreamExt;
use rig::client::CompletionClient;
use rig::client::ProviderClient;
use rig::completion::Prompt;
use rig::providers::openai;
use futures::stream;
use rig::streaming::StreamingPrompt;

use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();

    let (api_key, base_url, model) = (
        env::var("OPENAI_API_KEY").expect("custom key must be set"),
        env::var("OPENAI_API_URL").expect("base url must be set"),
        env::var("OPENAI_MODEL").expect("model must be set"),
    );
    let client = openai::client::Client::builder()
        .base_url(base_url)
        .api_key(api_key)
        .build()?;

    let agent = client
        .agent(model)
        .preamble("You are a helpful assistant")
        .name("Bob")
        .build();

    let prompt = "What is the rust programming Language?";
    let response = agent.prompt(prompt).await?;
    println!("Agent: {}", response);
    // let mut stream = agent.stream_prompt(prompt).await;

    // while let Some(item) = stream.next().await {
    //     let response = item.ok().unwrap();
    //     println!("{response:?}");
    // }


    Ok(())
}
