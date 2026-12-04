use axum::Router;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::*;
use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager,
    StreamableHttpService, StreamableHttpServerConfig,
};
use rmcp::{schemars, tool, tool_router};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Debug, Serialize, Deserialize, schemars::JsonSchema, Clone)]
struct Product {
    sku: String,
    name: String,
    quantity: u32,
}

#[derive(Debug, Serialize, Deserialize, schemars::JsonSchema)]
struct StockUpdate {
    sku: String,
    adjustment: i32,
}

#[derive(Clone)]
struct InventoryManager {
    db: Arc<RwLock<Vec<Product>>>,
}

#[tool_router(server_handler)]
impl InventoryManager {
    #[tool(description = "Updates the stock level for a specific product")]
    async fn update_stock(
        &self,
        Parameters(args): Parameters<StockUpdate>,
    ) -> Result<CallToolResult, ErrorData> {
        let mut data = self.db.write().await;
        if let Some(product) = data.iter_mut().find(|p| p.sku == args.sku) {
            let new_qty = (product.quantity as i32 + args.adjustment).max(0) as u32;
            product.quantity = new_qty;
            return Ok(CallToolResult::success(vec![ContentBlock::text(
                format!("Updated {} to quantity {}.", product.name, product.quantity)
            )]));
        }
        Ok(CallToolResult::error(vec![ContentBlock::text("Product SKU not found.")]))
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "debug".to_string().into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let ct = tokio_util::sync::CancellationToken::new();

    let manager = InventoryManager {
        db: Arc::new(RwLock::new(vec![
            Product { sku: "APP-001".into(), name: "Apple".into(), quantity: 50 },
            Product { sku: "ORG-002".into(), name: "Orange".into(), quantity: 30 },
        ])),
    };

    let service = StreamableHttpService::new(
        move || Ok(manager.clone()),
        LocalSessionManager::default().into(),
        StreamableHttpServerConfig::default()
            .with_cancellation_token(ct.child_token())
            .with_legacy_session_mode(false) // Ensure stateless for 2026-07-28
            .with_json_response(true),        // Return plain JSON for simple tool calls
    );

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let router = Router::new()
        .route_service("/mcp", service)
        .layer(cors);

    let tcp_listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    
    axum::serve(tcp_listener, router)
        .with_graceful_shutdown(async move {
            tokio::signal::ctrl_c().await.unwrap();
            ct.cancel();
        })
        .await?;

    Ok(())
}

