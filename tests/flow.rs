#[tokio::test]
async fn test_signup_create_listing_and_reservation_flow() -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();

    // Signup user
    let signup_resp = client.post("http://localhost:8080/users/signup")
        .json(&serde_json::json!({
            "username": "testuser",
            "password": "password",
            "name": "Test User"
        }))
        .send()
        .await?;

    println!("signup response: {:?}",signup_resp);
    assert!(signup_resp.status().is_success());

    let signup_json: serde_json::Value = signup_resp.json().await?;
    let user_id = signup_json["id"].as_str()
        .expect("signup response missing user id");

    println!("The user id: {}",user_id);

    // Create listing
    let listing_resp = client.post("http://localhost:8080/listings/create")
        .json(&serde_json::json!({
            "owner_id": user_id,
            "title": "Test Listing",
            "description": "A nice place",
            "base_price_amount": 5000,
            "max_guests": 3
        }))
        .send()
        .await?;

    println!("listing response: {:?}",listing_resp);
    assert!(listing_resp.status().is_success());

    let listing_json: serde_json::Value = listing_resp.json().await?;
    let listing_id = listing_json["id"].as_str()
        .expect("listing response missing id");

    println!("The listing id: {}",listing_id);
    // Create reservation
    let reservation_resp = client.post("http://localhost:8080/reservations")
        .json(&serde_json::json!({
            "listing_id": listing_id,
            "user_id": user_id,
            "start_date": "2025-10-01",
            "end_date": "2025-10-05",
            "nights": 4,
            "currency": "INR",
            "idempotency_key": null
        }))
        .send()
        .await?;
    
    println!("reservation response: {:?}",reservation_resp);
    assert!(reservation_resp.status().is_success());

    let reservation_json: serde_json::Value = reservation_resp.json().await?;
    let reservation_id = reservation_json["id"].as_str()
        .expect("reservation response missing id");
    println!("The reservation id: {}",reservation_id);

    Ok(())
}
