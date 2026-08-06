use reqwest::Client;
use serde_json::json;

// Assuming API runs at localhost:8080 during test
const BASE_URL: &str = "http://localhost:8080";
const JWT_TOKEN: &str = "YOUR_JWT_HERE"; // In a real test suite, you'd dynamically mint a token

async fn get_client() -> Client {
    Client::new()
}

#[tokio::test]
async fn test_missing_idempotency_key() {
    let client = get_client().await;
    
    let res = client
        .post(&format!("{}/v1/transfers", BASE_URL))
        .header("Authorization", format!("Bearer {}", JWT_TOKEN))
        .json(&json!({
            "from_account_id": "acc_123",
            "to_account_id": "acc_456",
            "amount": 1000,
            "currency": "USD"
        }))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(res.status().as_u16(), 400);
}

#[tokio::test]
async fn test_rate_limiting() {
    let client = get_client().await;
    
    // Fire 105 requests
    let mut tasks = vec![];
    for _ in 0..105 {
        let client_clone = client.clone();
        tasks.push(tokio::spawn(async move {
            client_clone
                .post(&format!("{}/v1/transfers", BASE_URL))
                .header("X-Idempotency-Key", uuid::Uuid::new_v4().to_string())
                .header("Authorization", format!("Bearer {}", JWT_TOKEN))
                .json(&json!({
                    "from_account_id": "acc_123",
                    "to_account_id": "acc_456",
                    "amount": 100,
                    "currency": "USD"
                }))
                .send()
                .await
                .expect("Failed to send request")
                .status()
        }));
    }

    let mut responses = vec![];
    for task in tasks {
        let status = task.await.unwrap();
        responses.push(status);
    }

    let too_many = responses.iter().filter(|&&s| s.as_u16() == 429).count();
    assert!(too_many > 0, "Rate limiting should return 429 Too Many Requests");
}
