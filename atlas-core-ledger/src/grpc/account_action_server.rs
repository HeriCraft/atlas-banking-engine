use tonic::{Request, Response, Status};
use sqlx::PgPool;
use uuid::Uuid;

use crate::grpc::auth_server::proto;

use proto::account_action_service_server::AccountActionService;
use proto::{AccountOverrideRequest, ActionResponse, OverrideAction};

pub struct GrpcAccountActionServer {
    pool: PgPool,
}

impl GrpcAccountActionServer {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[tonic::async_trait]
impl AccountActionService for GrpcAccountActionServer {
    async fn execute_override(&self, request: Request<AccountOverrideRequest>) -> Result<Response<ActionResponse>, Status> {
        let req = request.into_inner();
        let account_id = Uuid::parse_str(&req.account_id)
            .map_err(|_| Status::invalid_argument("Invalid account ID"))?;

        let justification = req.justification.ok_or_else(|| Status::invalid_argument("Justification is mandatory"))?;
        
        let new_status = match req.action() {
            OverrideAction::ActionActivate => "ACTIVE",
            OverrideAction::ActionFreeze => "FROZEN",
            OverrideAction::ActionUnfreeze => "ACTIVE",
            OverrideAction::ActionSoftDelete => "TERMINATED",
            _ => return Err(Status::invalid_argument("Invalid action")),
        };

        let mut tx = self.pool.begin().await.map_err(|e| Status::internal(e.to_string()))?;

        // 1. Save justification
        let doc_id = Uuid::new_v4();
        let uploader_id = Uuid::new_v4(); // Extract from token in real implementation

        sqlx::query!(
            "INSERT INTO justification_documents (id, uploader_id, document_url, document_hash) VALUES ($1, $2, $3, $4)",
            doc_id, uploader_id, justification.document_url, justification.document_hash
        )
        .execute(&mut *tx)
        .await
        .map_err(|e| Status::internal(e.to_string()))?;

        // 2. Update account
        sqlx::query!(
            "UPDATE accounts SET status = $1, updated_at = CURRENT_TIMESTAMP WHERE id = $2",
            new_status, account_id
        )
        .execute(&mut *tx)
        .await
        .map_err(|e| Status::internal(e.to_string()))?;

        // 3. Log Audit
        let action_str = match req.action() {
            OverrideAction::ActionActivate => "ACCOUNT_ACTIVATE",
            OverrideAction::ActionFreeze => "ACCOUNT_FREEZE",
            OverrideAction::ActionUnfreeze => "ACCOUNT_UNFREEZE",
            OverrideAction::ActionSoftDelete => "ACCOUNT_TERMINATE",
            _ => "UNKNOWN",
        };

        let audit_id = Uuid::new_v4();
        sqlx::query!(
            "INSERT INTO audit_logs (id, actor_id, actor_type, action, target_id, target_type, reason, justification_document_id) 
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
            audit_id, uploader_id, "USER", action_str, account_id, "ACCOUNT", justification.reason, doc_id
        )
        .execute(&mut *tx)
        .await
        .map_err(|e| Status::internal(e.to_string()))?;

        tx.commit().await.map_err(|e| Status::internal(e.to_string()))?;

        // Publish Redpanda events
        // e.g. AccountFrozen, AccountUnfrozen...
        // For brevity, relying on DB audit.

        Ok(Response::new(ActionResponse {
            success: true,
            audit_id: audit_id.to_string(),
        }))
    }
}
