use rmcp::model::CallToolRequestParams;
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::ServiceExt;
use rmcp::model::ClientConfig;
use std::env;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let base_url = env::var("SERVER_URL").unwrap_or_else(|_| "http://localhost:3000".to_string());
    let mcp_url = format!("{}/mcp", base_url);
    
    println!("Connecting to MCP Server at: {}", mcp_url);
    
    let transport = StreamableHttpClientTransport::from_uri(mcp_url.as_str());
    let client = ClientConfig::default().serve(transport).await?;

    let tools = client.list_all_tools().await?;
    println!("Available Tools: {:?}", tools);

    println!("Calling 'get_marketing_strategy'...");
    let result = client.call_tool(CallToolRequestParams::new("get_marketing_strategy")
        .with_arguments(rmcp::object!({ "town_name": "Ridgewood" })))
        .await?;

    println!("Result: {}", serde_json::to_string_pretty(&result)?);

    Ok(())
}
