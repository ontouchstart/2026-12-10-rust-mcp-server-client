use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum InfluenceType {
    RealEstate,
    BusinessOwner,
    CivicLeader,
    ContentCreator,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Coordinates {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChamberInfo {
    pub is_active: bool,
    pub website_url: String,
    pub primary_focus: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CommunityInfluencer {
    pub name: String,
    pub title: String,
    pub influence_type: InfluenceType,
    pub social_handle: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RealEstateStats {
    pub average_home_value: f64,
    pub inventory_velocity: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Municipality {
    pub id: u64,
    pub name: String,
    pub state_code: String,
    pub county: String,
    pub zip_codes: Vec<String>,
    pub coordinates: Coordinates,
    pub chamber_of_commerce: ChamberInfo,
    pub community_influencers: Vec<CommunityInfluencer>,
    pub real_estate_stats: RealEstateStats,
    pub tags: Vec<String>,
}

impl Municipality {
    /// Factory function to create the Ridgewood dataset
    pub fn get_ridgewood_data() -> Self {
        Self {
            id: 101,
            name: "Ridgewood".to_string(),
            state_code: "NJ".to_string(),
            county: "Bergen".to_string(),
            zip_codes: vec!["07660".to_string()],
            coordinates: Coordinates {
                latitude: 40.912,
                longitude: -74.008,
            },
            chamber_of_commerce: ChamberInfo {
                is_active: true,
                website_url: "https://ridgewoodchamber.org".to_string(),
                primary_focus: "Main Street Economic Development".to_string(),
            },
            community_influencers: vec![
                CommunityInfluencer {
                    name: "Sean McCooe".to_string(),
                    title: "The Finder / Unofficial Mayor".to_string(),
                    influence_type: InfluenceType::RealEstate,
                    social_handle: "@seanmccoe_re".to_string(),
                },
            ],
            real_estate_stats: RealEstateStats {
                average_home_value: 1200000.0,
                inventory_velocity: "High".to_string(),
            },
            tags: vec!["Walkable".to_string(), "Top-Rated Schools".to_string(), "CommuterHub".to_string()],
        }
    }
}
