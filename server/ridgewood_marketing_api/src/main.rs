use ridgewood_marketing_api::Municipality;

#[tokio::main]
async fn main() {
    // Fetch the data from our library
    let ridgewood = Municipality::get_ridgewood_data();

    // Serialize to JSON (Simulating an API Response)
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
