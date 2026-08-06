use tonic::{Request, Response, Status};
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use rand::{Rng, distributions::Alphanumeric};

pub mod proto {
    tonic::include_proto!("atlas.auth.v1");
}

use proto::auth_service_server::AuthService;
use proto::user_management_service_server::UserManagementService;
use proto::{
    LoginRequest, LoginResponse, UserRole,
    CreateUserRequest, CreateUserResponse,
    CreateCustomerRequest, CreateCustomerResponse,
    CustomerPasswordResetRequest, ActionResponse
};

pub struct GrpcAuthServer {
    pool: PgPool,
}

impl GrpcAuthServer {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[tonic::async_trait]
impl AuthService for GrpcAuthServer {
    async fn login(&self, _request: Request<LoginRequest>) -> Result<Response<LoginResponse>, Status> {
        // Implement token generation and auth logic here
        // For now, this is a placeholder
        Ok(Response::new(LoginResponse {
            token: "dummy_jwt_token".to_string(),
            role: UserRole::RoleCustomer.into(),
        }))
    }
}

pub struct GrpcUserManagementServer {
    pool: PgPool,
}

impl GrpcUserManagementServer {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn generate_secure_password() -> String {
        let rng = rand::rng();
        rng.sample_iter(&Alphanumeric)
            .take(16)
            .map(char::from)
            .collect()
    }
}

#[tonic::async_trait]
impl UserManagementService for GrpcUserManagementServer {
    async fn create_user(&self, request: Request<CreateUserRequest>) -> Result<Response<CreateUserResponse>, Status> {
        let req = request.into_inner();
        let user_id = Uuid::new_v4();
        let pwd_hash = Self::generate_secure_password(); // Placeholder for actual hash

        // In a real implementation, we would extract the caller's ID and role from JWT claims
        // to set `created_by` and validate they have permission to create this specific role.

        // Get Role ID
        let role_id = match req.role() {
            UserRole::RoleSuperadmin => Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
            UserRole::RoleAdmin => Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap(),
            UserRole::RoleAgent => Uuid::parse_str("00000000-0000-0000-0000-000000000003").unwrap(),
            UserRole::RoleFrontoffice => Uuid::parse_str("00000000-0000-0000-0000-000000000004").unwrap(),
            UserRole::RoleBackoffice => Uuid::parse_str("00000000-0000-0000-0000-000000000005").unwrap(),
            _ => return Err(Status::invalid_argument("Invalid user role specified")),
        };

        sqlx::query!(
            "INSERT INTO users (id, email, password_hash, role_id) VALUES ($1, $2, $3, $4)",
            user_id, req.email, pwd_hash, role_id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?;

        Ok(Response::new(CreateUserResponse {
            id: user_id.to_string(),
            created_at: Some(prost_types::Timestamp {
                seconds: Utc::now().timestamp(),
                nanos: 0,
            }),
        }))
    }

    async fn create_customer(&self, request: Request<CreateCustomerRequest>) -> Result<Response<CreateCustomerResponse>, Status> {
        let req = request.into_inner();
        let customer_id = Uuid::new_v4();
        let pwd_hash = Self::generate_secure_password(); // In reality, we hash it.

        // Mock onboarded_by ID for now (must be extracted from JWT)
        let agent_id = Uuid::new_v4();

        sqlx::query!(
            "INSERT INTO customers (id, email, password_hash, onboarded_by) VALUES ($1, $2, $3, $4)",
            customer_id, req.email, pwd_hash, agent_id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?;

        Ok(Response::new(CreateCustomerResponse {
            customer_id: customer_id.to_string(),
            created_at: Some(prost_types::Timestamp {
                seconds: Utc::now().timestamp(),
                nanos: 0,
            }),
        }))
    }

    async fn reset_customer_password(&self, request: Request<CustomerPasswordResetRequest>) -> Result<Response<ActionResponse>, Status> {
        let req = request.into_inner();
        let customer_id = Uuid::parse_str(&req.customer_id)
            .map_err(|_| Status::invalid_argument("Invalid customer ID format"))?;

        let justification = req.justification.ok_or_else(|| Status::invalid_argument("Justification is mandatory"))?;
        let _new_password = Self::generate_secure_password(); // Implementation would hash and update

        let mut tx = self.pool.begin().await.map_err(|e| Status::internal(e.to_string()))?;

        // 1. Save justification
        let doc_id = Uuid::new_v4();
        let uploader_id = Uuid::new_v4(); // Extract from token

        sqlx::query!(
            "INSERT INTO justification_documents (id, uploader_id, document_url, document_hash) VALUES ($1, $2, $3, $4)",
            doc_id, uploader_id, justification.document_url, justification.document_hash
        )
        .execute(&mut *tx)
        .await
        .map_err(|e| Status::internal(e.to_string()))?;

        // 2. Log Audit
        sqlx::query!(
            "INSERT INTO audit_logs (id, actor_id, actor_type, action, target_id, target_type, reason, justification_document_id) 
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
            Uuid::new_v4(), uploader_id, "USER", "CUSTOMER_PASSWORD_RESET", customer_id, "CUSTOMER", justification.reason, doc_id
        )
        .execute(&mut *tx)
        .await
        .map_err(|e| Status::internal(e.to_string()))?;

        tx.commit().await.map_err(|e| Status::internal(e.to_string()))?;

        Ok(Response::new(ActionResponse {
            success: true,
            audit_id: doc_id.to_string(),
        }))
    }
}
