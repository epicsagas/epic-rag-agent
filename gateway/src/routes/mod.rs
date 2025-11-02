pub mod analytics;
pub mod ask;
pub mod auth;
pub mod config;
pub mod conversations;
pub mod documents;
pub mod health;

pub use ask::ask_handler;
pub use auth::login_handler;
pub use health::health_handler;

// New route handlers
pub use analytics::{get_quality_metrics, get_usage_analytics};
pub use config::{get_rag_config, update_rag_config};
pub use conversations::{
    create_conversation, delete_conversation, get_conversation, get_conversation_messages,
    list_conversations,
};
pub use documents::{
    delete_document, get_document, get_document_status, list_documents, upload_document,
};
