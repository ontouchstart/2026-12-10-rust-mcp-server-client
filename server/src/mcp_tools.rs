use rmcp::{
    handler::server::wrapper::Parameters,
    tool,
    tool_router,
    model::CallToolResult,
    ErrorData as McpError,
    schemars,
};
use serde::{Deserialize, Serialize};
use ridgewood_marketing_api::Municipality;

#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema)]
pub struct TownArgs {
    pub town_name: String,
}

#[derive(Clone)]
pub struct MarketingTools;

#[tool_router(server_handler)]
impl MarketingTools {
    #[tool(description = "Get general statistics, coordinates, and chamber of commerce info for a town.")]
    pub async fn get_municipality_info(&self, Parameters(_args): Parameters<TownArgs>) -> Result<CallToolResult, McpError> {
        let data = Municipality::get_ridgewood_data();
        Ok(CallToolResult::success(vec![
            rmcp::model::ContentBlock::text(serde_json::to_string(&data).unwrap_or_default())
        ]))
    }

    #[tool(description = "Get a list of local influencers for a specific town.")]
    pub async fn get_influencers(&self, Parameters(_args): Parameters<TownArgs>) -> Result<CallToolResult, McpError> {
        let data = Municipality::get_ridgewood_data();
        Ok(CallToolResult::success(vec![
            rmcp::model::ContentBlock::text(serde_json::to_string(&data.community_influencers).unwrap_or_default())
        ]))
    }

    #[tool(description = "Generate a structured marketing blueprint based on local demographics and influencer data.")]
    pub async fn get_marketing_strategy(&self, Parameters(_args): Parameters<TownArgs>) -> Result<CallToolResult, McpError> {
        let data = Municipality::get_ridgewood_data();
        let strategy = serde_json::json!({
            "strategy_name": "High-Value Local Engagement",
            "target_audience": "High-income homeowners and local professionals (Median Home Value: $1.2M)",
            "key_channels": ["Instagram (Influencer-led)", "Local Chamber of Commerce Events", "Walkable District Signage"],
            "influencer_hook": format!("Partner with {} to establish local authority.", data.community_influencers[0].name),
            "recommended_budget_allocation": {
                "social_ads": "40%",
                "influencer_partnerships": "40%",
                "local_events": "20%"
            },
            "unique_selling_point": "Leveraging Ridgewood's 'Walkable' and 'Top-Rated Schools' status for premium branding."
        });
        
        Ok(CallToolResult::success(vec![
            rmcp::model::ContentBlock::text(strategy.to_string())
        ]))
    }
}
