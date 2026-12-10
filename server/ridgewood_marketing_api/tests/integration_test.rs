use ridgewood_marketing_api::Municipality;

#[test]
fn test_ridgewood_data_integrity() {
    let ridgewood = Municipality::get_ridgewood_data();
    
    // Verify Name
    assert_eq!(ridgewood.name, "Ridgewood");
    
    // Verify Influence Type (The Finder / Unofficial Mayor)
    assert_eq!(ridgewood.community_influencers.len(), 1);
    assert_eq!(
        ridgewood.community_influencers[0].influence_type, 
        ridgewood_marketing_api::InfluenceType::RealEstate
    );
}

#[test]
fn test_json_serialization() {
    let ridgewood = Municipality::get_ridgewood_data();
    
    // 1. Serialize to JSON string
    let json_string = serde_json::to_string(&ridgewood).expect("Failed to serialize");
    
    // 2. Deserialize it back into a Municipality struct
    // This proves the JSON is valid and structurally correct
    let deserialized: Municipality = serde_json::from_str(&json_string).expect("Failed to deserialize");
    
    // 3. Assert the data survived the round-trip perfectly
    assert_eq!(deserialized.name, "Ridgewood");
    assert_eq!(deserialized.id, 101);
    assert_eq!(deserialized.state_code, "NJ");
}

