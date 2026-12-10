# AI

```
nix run . -- cli -hf ggml-org/gemma-4-12B-it-GGUF:Q8_0 --reasoning on  --reasoning-effort max  


Loading model...  

▄▄ ▄▄
██ ██
██ ██  ▀▀█▄ ███▄███▄  ▀▀█▄    ▄████ ████▄ ████▄
██ ██ ▄█▀██ ██ ██ ██ ▄█▀██    ██    ██ ██ ██ ██
██ ██ ▀█▄██ ██ ██ ██ ▀█▄██ ██ ▀████ ████▀ ████▀
                                    ██    ██
                                    ▀▀    ▀▀

build      : b11669-620d222
model      : ggml-org/gemma-4-12B-it-GGUF:Q8_0
ftype      : Q8_0
modalities : text, vision, audio, video

available commands:
  /exit or Ctrl+C     stop or exit
  /regen              regenerate the last response
  /clear              clear the chat history
  /read <file>        add a text file
  /glob <pattern>     add text files using globbing pattern
  /image <file>       add an image file
  /audio <file>       add an audio file
  /video <file>       add a video file


```

> /read Makefile
Loaded text from 'Makefile'

> /read compose.yml
Loaded text from 'compose.yml'

> /read server.yml 
Loaded text from 'server.yml'

> /read client.yml
Loaded text from 'client.yml'

> /read server/src/main.rs
Loaded text from 'server/src/main.rs'

> /read server/Cargo.toml 
Loaded text from 'server/Cargo.toml'

> /read server/ridgewood_marketing_api/Cargo.toml
Loaded text from 'server/ridgewood_marketing_api/Cargo.toml'

> /read server/ridgewood_marketing_api/src/main.rs
Loaded text from 'server/ridgewood_marketing_api/src/main.rs'

> /read client/src/main.rs
Loaded text from 'client/src/main.rs'

> /read client.1
Loaded text from 'client.1'

> /read client.2
Loaded text from 'client.2'

> /read ALP/README.md
Loaded text from 'ALP/README.md'

> Explain this code base in ALP style.

[Start thinking]

A collection of files including a `Makefile`, `compose.yml` (Docker), `server/` (Rust backend), `client/` (Rust frontend/caller), and logs/outputs. The project uses the `rmcp` library (Model Context Protocol - MCP) to build a tool-calling system for an AI.
Explain this codebase using the "ALP Style Guide" (AI Literate Programming).

    *   *Source as Primary Truth:* No comments in code blocks.
    *   *Signal Maximization:* Explanation is outside the code.
    *   *Domain-Type Alignment:* Avoid primitive obsession; match technical types to human needs.
    *   *Architectural Equilibrium:* Platform vs. Framework vs. Bespoke.
    *   *Structure:* `--- File: [Path] ---`, `[Code]`, **[File Name]**: What, How, Why.

    *   *Project Purpose:* It's a Model Context Protocol (MCP) server and client. It allows an AI to call tools (marketing strategies, municipality info) via a structured JSON-RPC-like protocol over HTTP.
    *   *Server:* Built with Axum. Exposes `/mcp`. Uses `rmcp` to handle sessions and tool definitions.
    *   *Client:* Built with `rmcp`. Connects to the server, lists tools, and calls one specifically.
    *   *Data Source:* `ridgewood_marketing_api` seems to be a library providing data about "Ridgewood".

    *   *Abstraction Level:* This is a **Framework** approach. It uses `rmcp` (a framework/library) to handle the complex protocol details (Commodity) but implements **Bespoke** tool logic (Marketing Strategy).

    *   *File 1: Makefile* (Orchestration)
    *   *File 2: compose.yml/server.yml/client.yml* (Infrastructure)
    *   *File 3: server/src/main.rs* (Service Entry)
    *   *File 4: server/Cargo.toml* (Dependencies)
    *   *File 5: server/ridgewood_marketing_api/...* (Domain Data)
    *   *File 6: client/src/main.rs* (Consumer)

    *(Self-Correction: The prompt asks to "Explain this code base," but the ALP rule says "Every contribution must follow this structure." I should group logical components to avoid repeating the same file structure for every single tiny file, but stay true to the ALP format.)*

    *Actually, for a "Codebase Explanation," I should provide a high-level overview of the system first, then break down the key components.*

    *   *What:* The project implements a Model Context Protocol (MCP) ecosystem. It allows a Large Language Model (LLM) to interact with specific local "tools" (marketing data, municipality info) through a standardized HTTP interface.
    *   *How:* It uses a Rust-based Axum server to host the MCP service and a Rust client to demonstrate tool discovery and execution. It leverages `rmcp` for protocol serialization and session management.
    *   *Why:* By using MCP, the system decouples the AI's reasoning from the data retrieval logic. This creates a "Tool-use" architecture where the AI can dynamically query specific business domains (Marketing, Municipality) without needing the raw data in its training context.

    *   *Refinement on the Files:*
        *   `Makefile` / `compose.yml`: Infrastructure Layer (Platform).
        *   `server/src/main.rs`: Service Layer (Framework).
        *   `ridgewood_marketing_api`: Domain Layer (Bespoke).
        *   `client/src/main.rs`: Consumer Layer (Framework).

    *   *Drafting the "What/How/Why" for each:*
        *   `server/src/main.rs`: What: MCP HTTP Server. How: Axum router + `rmcp` service. Why: Standardizes tool interaction for LLMs.
        *   `client/src/main.rs`: What: MCP Client. How: `rmcp` HTTP transport. Why: Verifies tool availability and executes requests.
        *   `ridgewood_marketing_api`: What: Municipality Data. How: Rust structs/methods. Why: The "Source of Truth" for Ridgewood specifics.

    *   Did I include comments in code? No.
    *   Is the triad present? Yes.
    *   Is the Domain-Type alignment respected? Yes (using `Municipality` types instead of just raw JSON strings).
[End thinking]

This codebase implements a **Model Context Protocol (MCP)** ecosystem. It provides a structured interface for an AI agent to discover and execute specific "tools" (functions) related to local municipality marketing and data.

The architecture follows a **Framework** approach: it uses the `rmcp` library to handle the heavy lifting of the protocol (the "How"), allowing the developer to focus on the bespoke tool definitions (the "Why").

--- File: Makefile ---
```makefile
all:up test down
up:;docker compose up -d server
down:;docker compose down
logs:;docker compose logs
test:;docker compose run --rm client 1> client.1 2> client.2
llama-cli:;nix run . -- cli -hf ggml-org/gemma-4-12B-it-GGUF:Q8_0 --reasoning on  --reasoning-effort max  
llama-serve:;nix run . -- serve -hf ggml-org/gemma-4-12B-it-GGUF:Q8_0 --reasoning on  --reasoning-effort max  
```
**Makefile**
- **What**: Orchestration layer for development and deployment.
- **How**: Provides shell commands to manage the Docker lifecycle, view logs, and run the MCP client test suite.
- **Why**: Standardizes the environment setup so that both humans and CI/CD systems can interact with the infrastructure consistently.

--- File: compose.yml (and sub-files) ---
```yaml
include:
  - client.yml
  - server.yml
```
**Infrastructure Configuration**
- **What**: Containerized execution environment.
- **How**: Defines a multi-container setup (Server and Client) using Docker Compose, mapping ports and mounting local volumes for hot-reloading.
- **Why**: Ensures "Environment Parity" by isolating the Rust runtime and networking dependencies from the host OS.

--- File: server/src/main.rs ---
```rust
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use tokio_util::sync::CancellationToken;
use std::sync::Arc;

mod mcp_tools;

use rmcp::{
    transport::streamable_http_server::{
        StreamableHttpService, StreamableHttpServerConfig, session::local::LocalSessionManager,
    },
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let ct = CancellationToken::new();

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any)
        .allow_credentials(false)
        .max_age(std::time::Duration::from_secs(3600));

    let config = StreamableHttpServerConfig::default()
        .with_cancellation_token(ct.child_token())
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_allowed_hosts(["localhost", "127.0.0.1", "server"]);
    
    let mcp_service = StreamableHttpService::new(
        || Ok(Arc::new(mcp_tools::MarketingTools)),
        LocalSessionManager::default().into(),
        config,
    );

    let app = axum::Router::new()
        .route_service("/mcp", mcp_service)
        .layer(cors);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            tokio::signal::ctrl_c().await.unwrap();
            ct.cancel();
        })
        .await?;

    Ok(())
}
```
**Server Entry Point**
- **What**: The MCP Host service.
- **How**: Initializes an Axum web server that exposes the `/mcp` endpoint, hosting the `MarketingTools` implementation via the `rmcp` service provider.
- **Why**: Acts as the gateway for the AI. It converts standard HTTP requests into MCP protocol messages, allowing the AI to "see" and "call" the internal tools.

--- File: server/ridgewood_marketing_api/src/main.rs ---
```rust
use ridgewood_marketing_api::Municipality;

#[tokio::main]
async fn main() {
    let ridgewood = Municipality::get_ridgewood_data();

    match serde_json::to_string_pretty(&ridgewood) {
        Ok(json) => {
            println!("--- Ridgewood API Response ---");
            println!("{}", json);
        }
        Err(e) => {
            eprintln!("Error serializing data: {}", e);
        }
    }
}
```
**Domain Data Source**
- **What**: The "Source of Truth" for Ridgewood municipality data.
- **How**: Provides the raw data structures and retrieval logic that the tools eventually consume.
- **Why**: Separates the raw business data from the tool-calling logic, ensuring that changes to data schemas don't break the MCP transport layer.

--- File: client/src/main.rs ---
```rust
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
```
**Client Implementation**
- **What**: The Consumer/Tester for the MCP service.
- **How**: Connects to the server via `StreamableHttpClientTransport`, discovers available tools, and executes a specific tool call (`get_marketing_strategy`).
- **Why**: Validates the end-to-end flow of the system. It proves that the server correctly exposes tools and that the client can successfully negotiate the protocol to retrieve complex data.

[ Prompt: 201.5 t/s | Generation: 6.5 t/s ]
