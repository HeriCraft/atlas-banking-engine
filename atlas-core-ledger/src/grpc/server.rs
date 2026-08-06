use tonic::{Request, Response, Status};

use crate::application::services::LedgerAppService;
use crate::domain::errors::LedgerError;

pub mod proto {
    tonic::include_proto!("ledger");
}

use proto::ledger_server::Ledger;
use proto::{
    CreateAccountRequest, CreateAccountResponse,
    GetAccountBalanceRequest, GetAccountBalanceResponse,
    RecordTransactionRequest, RecordTransactionResponse
};

use atlas_core_ledger::domain::ports::{AuditPublisher, LedgerRepository};

pub struct GrpcLedgerServer<R, P> {
    app_service: LedgerAppService<R, P>,
}

impl<R, P> GrpcLedgerServer<R, P>
where
    R: LedgerRepository,
    P: AuditPublisher,
{
    pub fn new(app_service: LedgerAppService<R, P>) -> Self {
        Self { app_service }
    }
}

impl From<LedgerError> for Status {
    fn from(err: LedgerError) -> Self {
        match err {
            LedgerError::AccountNotFound(_) => Status::not_found(err.to_string()),
            LedgerError::InsufficientFunds(_) => Status::failed_precondition(err.to_string()),
            LedgerError::CurrencyMismatch => Status::failed_precondition(err.to_string()),
            LedgerError::InvalidAmount(_) => Status::invalid_argument(err.to_string()),
            LedgerError::AccountNotActive(_) => Status::failed_precondition(err.to_string()),
            LedgerError::SelfTransferNotAllowed => Status::invalid_argument(err.to_string()),
            LedgerError::TransactionAlreadyExists => Status::already_exists(err.to_string()),
            LedgerError::InvalidUuid(_) => Status::invalid_argument(err.to_string()),
            _ => Status::internal("Internal server error"),
        }
    }
}

#[tonic::async_trait]
impl<R, P> Ledger for GrpcLedgerServer<R, P>
where
    R: LedgerRepository + 'static,
    P: AuditPublisher + 'static,
{
    async fn create_account(&self, request: Request<CreateAccountRequest>) -> Result<Response<CreateAccountResponse>, Status> {
        let req = request.into_inner();
        
        let account_id = self.app_service.create_account(req.tenant_id, req.currency).await?;

        Ok(Response::new(CreateAccountResponse {
            account_id: account_id.to_string(),
            status: "SUCCESS".to_string(),
        }))
    }

    async fn get_account_balance(&self, request: Request<GetAccountBalanceRequest>) -> Result<Response<GetAccountBalanceResponse>, Status> {
        let req = request.into_inner();
        
        let account = self.app_service.get_account_balance(&req.account_id).await?;

        Ok(Response::new(GetAccountBalanceResponse {
            account_id: req.account_id,
            balance: account.balance.to_string(),
            currency: account.currency,
        }))
    }

    async fn record_transaction(&self, request: Request<RecordTransactionRequest>) -> Result<Response<RecordTransactionResponse>, Status> {
        let req = request.into_inner();
        
        let transaction_id = self.app_service.record_transaction(
            req.idempotency_key,
            &req.source_account_id,
            &req.destination_account_id,
            &req.amount,
            req.currency,
            req.description,
        ).await?;

        Ok(Response::new(RecordTransactionResponse {
            transaction_id: transaction_id.to_string(),
            status: "COMPLETED".to_string(),
        }))
    }
}
