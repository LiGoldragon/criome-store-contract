use serde::{Deserialize, Serialize};

// ── Shared types ─────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StoreOperation {
    Ingest,
    Export,
    Verify,
    Delete,
}

impl StoreOperation {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ingest => "ingest",
            Self::Export => "export",
            Self::Verify => "verify",
            Self::Delete => "delete",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RequestStatus {
    Pending,
    Complete,
    Failed,
}

impl RequestStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Complete => "complete",
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreRequest {
    pub request_id: String,
    pub operation: StoreOperation,
    pub hash: String,
    pub source_path: String,
    pub media_type: String,
    pub origin: String,
    pub origin_ref: String,
    pub status: RequestStatus,
    pub ts: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreResponse {
    pub request_id: String,
    pub status: RequestStatus,
    pub hash: String,
    pub size: i64,
    pub compressed_size: i64,
    pub error: String,
    pub ts: String,
}

/// Contract relation names.
pub const CONTRACT_RELATIONS: &[&str] = &[
    "store_request", "store_response",
];

/// Initialize contract relations in the given CozoDB instance.
pub fn init(db: &criome_cozo::CriomeDb) -> Result<(), Box<dyn std::error::Error>> {
    let script = include_str!("../AI-init.cozo");
    for stmt in criome_cozo::Script::from_str(script) {
        if !stmt.trim().is_empty() {
            db.run_script(stmt)?;
        }
    }
    Ok(())
}
