pub mod analytics;
pub mod ask;
pub mod auth;
pub mod config;
pub mod conversations;
pub mod documents;
pub mod health;
pub mod users;
pub mod versions;

pub use ask::ask_handler;
pub use health::health_handler;

// Analytics routes
pub use analytics::{get_quality_metrics, get_usage_analytics};

// Config routes
pub use config::{get_rag_config, update_rag_config};

// Conversation routes
pub use conversations::{
    create_conversation, delete_conversation, get_conversation, get_conversation_messages,
    list_conversations,
};

// Document routes
pub use documents::{
    delete_document, get_document, get_document_status, list_documents, upload_document,
};

// Auth routes (Phase 6)
pub use auth::{
    change_password, delete_account, get_current_user, login, logout, logout_all,
    refresh_token, register, request_password_reset, resend_verification, reset_password,
    verify_email,
};

// User management routes (Phase 6)
pub use users::{
    assign_role_endpoint, check_user_permission, deactivate_user_admin, get_audit_logs,
    get_my_profile, get_profile, get_user, get_user_permissions_endpoint,
    get_user_roles_endpoint, list_roles, list_users, remove_role_endpoint, update_my_profile,
    update_profile, update_user,
};
