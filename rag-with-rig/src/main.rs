#![allow(unused)]
use rig::{
    client::{CompletionClient, EmbeddingsClient, ProviderClient}, completion::Prompt, embeddings::EmbeddingsBuilder, providers::openai::{Client, CompletionRequest, TEXT_EMBEDDING_ADA_002}, vector_store::{VectorSearchRequest, VectorStoreIndex, in_memory_store::InMemoryVectorStore}
};
use rig_fastembed::FastembedModel;
use dotenvy::dotenv;
use std::env;

mod document;

use document::EmbeddedDocument;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();

    let (api_key, base_url, llm_model) = (
        env::var("OPENAI_API_KEY").expect("custom key must be set"),
        env::var("OPENAI_API_URL").expect("base url must be set"),
        env::var("OPENAI_MODEL").expect("model must be set"),
    );
    let openai_client = Client::builder()
        .base_url(base_url)
        .api_key(api_key)
        .build()?;
    let mut vector_store = InMemoryVectorStore::default();

    // Define documents to index
    let documents = vec![
        "Rig is a Rust library for building LLM-powered applications.",
        "RAG combines retrieval and generation for better accuracy.",
        "Vector stores enable semantic search over documents.",
    ];

    let fast_embed_client = rig_fastembed::Client::new();
    let model = fast_embed_client.embedding_model(&rig_fastembed::FastembedModel::AllMiniLML12V2);

    // Create embeddings and add to vector store
    let embeddings = EmbeddingsBuilder::new(model.clone())
        .documents(documents)?
        .build()
        .await?;

    vector_store.add_documents(embeddings);

    // Create a vector index from the in-memory vector store
    let vector_idx = vector_store.index(model);

    // let query = VectorSearchRequest::builder()
    //     .query("What is Vector Store?")
    //     .samples(2)
    //     .build()?;

    // // Query the vector store
    // let results = vector_idx.top_n::<String>(query).await?;
    // let mut documents:Vec<EmbeddedDocument> = vec![];
    // for (score, id, content) in results {
    //     documents.push(EmbeddedDocument::new(score, id, content));
    // }
    // documents.sort_by(|a,b|{
    //     ((b.score*100.0) as i64).cmp(&((a.score*100.0) as i64))
    // });

    let agent = openai_client
    .agent(llm_model)
    .preamble("You are a helpful assistant that answers questions using the provided context.")
    .dynamic_context(2, vector_idx)
    .build();
    
    // Use the agent
    let response = agent
        .prompt("What is Rig and how does it help with LLM applications?")
        .await?;

    println!("Agent response: {}", response);
    Ok(())
}