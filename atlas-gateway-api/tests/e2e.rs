use reqwest::{Client, multipart};
use serde_json::json;
use jsonwebtoken::{encode, Header, EncodingKey};
use serde::{Deserialize, Serialize};

const BASE_URL: &str = "http://localhost:8080";

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub role: String,
    pub exp: usize,
}

fn mint_jwt(sub: &str, role: &str) -> String {
    let claims = Claims {
        sub: sub.to_string(),
        role: role.to_string(),
        exp: 2000000000, // Year 2033
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret("super_secret".as_ref())
    ).unwrap()
}

async fn get_client() -> Client {
    Client::new()
}

#[tokio::test]
async fn test_missing_idempotency_key() {
    let client = get_client().await;
    let jwt = mint_jwt("admin_user", "ADMIN");
    
    let res = client
        .post(&format!("{}/v1/transfers", BASE_URL))
        .header("Authorization", format!("Bearer {}", jwt))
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
async fn test_rbac_agent_create_admin() {
    let client = get_client().await;
    let agent_jwt = mint_jwt("agent_user", "AGENT");

    let res = client
        .post(&format!("{}/v1/users", BASE_URL))
        .header("Authorization", format!("Bearer {}", agent_jwt))
        .json(&json!({
            "username": "new_admin",
            "password_hash": "hash123",
            "role": "ADMIN"
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 403);
}

#[tokio::test]
async fn test_password_reset_without_file() {
    let client = get_client().await;
    let agent_jwt = mint_jwt("agent_user", "AGENT");

    let form = multipart::Form::new()
        .text("user_id", "cust_123")
        .text("new_password_hash", "newhash")
        .text("reason", "forgot password");
        // deliberately missing "document"

    let res = client
        .post(&format!("{}/v1/auth/password-reset", BASE_URL))
        .header("Authorization", format!("Bearer {}", agent_jwt))
        .multipart(form)
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 400);
}

#[tokio::test]
async fn test_p2p_same_account_transfer() {
    let client = get_client().await;
    let cust_jwt = mint_jwt("acc_123", "CUSTOMER");

    let res = client
        .post(&format!("{}/v1/transfers", BASE_URL))
        .header("Authorization", format!("Bearer {}", cust_jwt))
        .header("X-Idempotency-Key", "idemp-same-account")
        .json(&json!({
            "from_account_id": "acc_123",
            "to_account_id": "acc_123",
            "amount": 500,
            "currency": "USD"
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 422);
}

#[tokio::test]
async fn test_customer_query_ledger() {
    let client = get_client().await;
    let cust_jwt = mint_jwt("acc_789", "CUSTOMER");

    // Try to query someone else's ledger
    let res_forbidden = client
        .get(&format!("{}/v1/accounts/acc_999", BASE_URL))
        .header("Authorization", format!("Bearer {}", cust_jwt))
        .send()
        .await
        .unwrap();

    assert_eq!(res_forbidden.status().as_u16(), 403);

    // Try to query own ledger
    let res_ok = client
        .get(&format!("{}/v1/accounts/acc_789", BASE_URL))
        .header("Authorization", format!("Bearer {}", cust_jwt))
        .send()
        .await
        .unwrap();

    assert_eq!(res_ok.status().as_u16(), 200);
}
