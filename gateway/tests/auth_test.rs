// Phase 6: Authentication System Tests

use epic_rag_gateway::{
    auth::{hash_password, verify_password, validate_password_strength},
    db::{
        create_pool,
        user_queries::*,
        // user_models::*,
    },
};
use sha2::Digest;
use sqlx::PgPool;
use uuid::Uuid;

// Test helper to set up database
async fn setup_test_db() -> PgPool {
    let database_url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://epic:epic@localhost:5432/epic_rag_test".to_string());
    
    create_pool(&database_url).await.expect("Failed to create test database pool")
}

// Test helper to clean up test data
async fn cleanup_test_user(pool: &PgPool, username: &str) {
    let _ = sqlx::query("DELETE FROM users WHERE username = $1")
        .bind(username)
        .execute(pool)
        .await;
}

// ============================================================================
// PASSWORD HASHING TESTS
// ============================================================================

#[tokio::test]
async fn test_password_hashing() {
    let password = "SecurePass123!";
    let hash = hash_password(password).expect("Failed to hash password");
    
    // Verify correct password
    assert!(verify_password(password, &hash).unwrap());
    
    // Verify incorrect password
    assert!(!verify_password("WrongPassword123!", &hash).unwrap());
}

#[tokio::test]
async fn test_password_validation() {
    // Valid password
    assert!(validate_password_strength("ValidPass123!").is_ok());
    
    // Too short
    assert!(validate_password_strength("Short1!").is_err());
    
    // Missing uppercase
    assert!(validate_password_strength("lowercase123!").is_err());
    
    // Missing lowercase
    assert!(validate_password_strength("UPPERCASE123!").is_err());
    
    // Missing digit
    assert!(validate_password_strength("NoDigitsHere!").is_err());
    
    // Missing special character
    assert!(validate_password_strength("NoSpecial123").is_err());
}

// ============================================================================
// USER CRUD TESTS
// ============================================================================

#[tokio::test]
async fn test_create_user() {
    let pool = setup_test_db().await;
    let username = format!("testuser_{}", Uuid::new_v4());
    let email = format!("{}@test.com", username);
    
    let password_hash = hash_password("TestPass123!").unwrap();
    
    let user = create_user(
        &pool,
        &username,
        &email,
        &password_hash,
        Some("Test User"),
    ).await;
    
    assert!(user.is_ok(), "Failed to create user: {:?}", user.err());
    let user = user.unwrap();
    
    assert_eq!(user.username, username);
    assert_eq!(user.email, email);
    assert_eq!(user.full_name, Some("Test User".to_string()));
    assert!(user.is_active);
    assert!(!user.is_verified);
    
    cleanup_test_user(&pool, &username).await;
}

#[tokio::test]
async fn test_duplicate_username() {
    let pool = setup_test_db().await;
    let username = format!("testuser_{}", Uuid::new_v4());
    let email1 = format!("{}@test.com", username);
    let email2 = format!("{}_2@test.com", username);
    
    let password_hash = hash_password("TestPass123!").unwrap();
    
    // Create first user
    let user1 = create_user(&pool, &username, &email1, &password_hash, None).await;
    assert!(user1.is_ok());
    
    // Try to create second user with same username
    let user2 = create_user(&pool, &username, &email2, &password_hash, None).await;
    assert!(user2.is_err());
    
    cleanup_test_user(&pool, &username).await;
}

#[tokio::test]
async fn test_get_user_by_username() {
    let pool = setup_test_db().await;
    let username = format!("testuser_{}", Uuid::new_v4());
    let email = format!("{}@test.com", username);
    let password_hash = hash_password("TestPass123!").unwrap();
    
    create_user(&pool, &username, &email, &password_hash, None).await.unwrap();
    
    let user = get_user_by_username(&pool, &username).await;
    assert!(user.is_ok());
    assert_eq!(user.unwrap().username, username);
    
    cleanup_test_user(&pool, &username).await;
}

#[tokio::test]
async fn test_get_user_by_email() {
    let pool = setup_test_db().await;
    let username = format!("testuser_{}", Uuid::new_v4());
    let email = format!("{}@test.com", username);
    let password_hash = hash_password("TestPass123!").unwrap();
    
    create_user(&pool, &username, &email, &password_hash, None).await.unwrap();
    
    let user = get_user_by_email(&pool, &email).await;
    assert!(user.is_ok());
    assert_eq!(user.unwrap().email, email);
    
    cleanup_test_user(&pool, &username).await;
}

// ============================================================================
// AUTHENTICATION FLOW TESTS
// ============================================================================

#[tokio::test]
async fn test_failed_login_attempts() {
    let pool = setup_test_db().await;
    let username = format!("testuser_{}", Uuid::new_v4());
    let email = format!("{}@test.com", username);
    let password_hash = hash_password("TestPass123!").unwrap();
    
    let user = create_user(&pool, &username, &email, &password_hash, None).await.unwrap();
    
    // Simulate failed login attempts
    for i in 1..=5 {
        let attempts = increment_failed_login(&pool, user.id).await.unwrap();
        assert_eq!(attempts, i);
    }
    
    // Check if account is locked
    let is_locked = is_account_locked(&pool, user.id).await.unwrap();
    assert!(is_locked);
    
    cleanup_test_user(&pool, &username).await;
}

#[tokio::test]
async fn test_successful_login_resets_attempts() {
    let pool = setup_test_db().await;
    let username = format!("testuser_{}", Uuid::new_v4());
    let email = format!("{}@test.com", username);
    let password_hash = hash_password("TestPass123!").unwrap();
    
    let user = create_user(&pool, &username, &email, &password_hash, None).await.unwrap();
    
    // Simulate some failed attempts
    increment_failed_login(&pool, user.id).await.unwrap();
    increment_failed_login(&pool, user.id).await.unwrap();
    
    // Successful login
    update_last_login(&pool, user.id).await.unwrap();
    
    // Check that failed attempts are reset
    let updated_user = get_user_by_id(&pool, user.id).await.unwrap();
    assert_eq!(updated_user.failed_login_attempts, 0);
    assert!(updated_user.last_login_at.is_some());
    
    cleanup_test_user(&pool, &username).await;
}

// ============================================================================
// EMAIL VERIFICATION TESTS
// ============================================================================

#[tokio::test]
async fn test_email_verification_flow() {
    let pool = setup_test_db().await;
    let username = format!("testuser_{}", Uuid::new_v4());
    let email = format!("{}@test.com", username);
    let password_hash = hash_password("TestPass123!").unwrap();
    
    let user = create_user(&pool, &username, &email, &password_hash, None).await.unwrap();
    assert!(!user.is_verified);
    
    // Create verification token
    let token = "test_verification_token";
    let token_hash = format!("{:x}", sha2::Sha256::digest(token.as_bytes()));
    let expires_at = chrono::Utc::now() + chrono::Duration::hours(24);
    
    let _ = create_email_verification_token(&pool, user.id, &token_hash, expires_at).await;
    
    // Use verification token
    let result = use_email_verification_token(&pool, &token_hash).await;
    assert!(result.is_ok());
    
    // Check user is verified
    let verified_user = get_user_by_id(&pool, user.id).await.unwrap();
    assert!(verified_user.is_verified);
    assert!(verified_user.email_verified_at.is_some());
    
    cleanup_test_user(&pool, &username).await;
}

// ============================================================================
// ROLE AND PERMISSION TESTS
// ============================================================================

#[tokio::test]
async fn test_assign_role() {
    let pool = setup_test_db().await;
    let username = format!("testuser_{}", Uuid::new_v4());
    let email = format!("{}@test.com", username);
    let password_hash = hash_password("TestPass123!").unwrap();
    
    let user = create_user(&pool, &username, &email, &password_hash, None).await.unwrap();
    
    // User should have 'user' role by default
    let roles = get_user_roles(&pool, user.id).await.unwrap();
    assert_eq!(roles.len(), 1);
    assert_eq!(roles[0].name, "user");
    
    // Assign admin role
    let result = assign_role_by_name(&pool, user.id, "admin").await;
    assert!(result.is_ok());
    
    // Check user now has admin role
    let roles = get_user_roles(&pool, user.id).await.unwrap();
    assert!(roles.iter().any(|r| r.name == "admin"));
    
    cleanup_test_user(&pool, &username).await;
}

#[tokio::test]
async fn test_check_permission() {
    let pool = setup_test_db().await;
    let username = format!("testuser_{}", Uuid::new_v4());
    let email = format!("{}@test.com", username);
    let password_hash = hash_password("TestPass123!").unwrap();
    
    let user = create_user(&pool, &username, &email, &password_hash, None).await.unwrap();
    
    // Regular user should have conversation permissions
    let has_conv_read = check_permission(&pool, user.id, "conversations", "read").await.unwrap();
    assert!(has_conv_read);
    
    // Regular user should NOT have user admin permissions
    let has_user_admin = check_permission(&pool, user.id, "users", "admin").await.unwrap();
    assert!(!has_user_admin);
    
    // Assign admin role
    assign_role_by_name(&pool, user.id, "admin").await.unwrap();
    
    // Now should have admin permissions
    let has_user_admin = check_permission(&pool, user.id, "users", "admin").await.unwrap();
    assert!(has_user_admin);
    
    cleanup_test_user(&pool, &username).await;
}

// ============================================================================
// REFRESH TOKEN TESTS
// ============================================================================

#[tokio::test]
async fn test_refresh_token_creation_and_retrieval() {
    let pool = setup_test_db().await;
    let username = format!("testuser_{}", Uuid::new_v4());
    let email = format!("{}@test.com", username);
    let password_hash = hash_password("TestPass123!").unwrap();
    
    let user = create_user(&pool, &username, &email, &password_hash, None).await.unwrap();
    
    let token_hash = "test_token_hash_unique";
    let expires_at = chrono::Utc::now() + chrono::Duration::days(7);
    
    let token = create_refresh_token(
        &pool,
        user.id,
        token_hash,
        expires_at,
        Some("Test Device"),
        None,
    ).await;
    
    assert!(token.is_ok());
    
    // Retrieve token
    let retrieved = get_refresh_token(&pool, token_hash).await;
    assert!(retrieved.is_ok());
    assert_eq!(retrieved.unwrap().user_id, user.id);
    
    cleanup_test_user(&pool, &username).await;
}

#[tokio::test]
async fn test_revoke_refresh_token() {
    let pool = setup_test_db().await;
    let username = format!("testuser_{}", Uuid::new_v4());
    let email = format!("{}@test.com", username);
    let password_hash = hash_password("TestPass123!").unwrap();
    
    let user = create_user(&pool, &username, &email, &password_hash, None).await.unwrap();
    
    let token_hash = format!("test_token_hash_{}", Uuid::new_v4());
    let expires_at = chrono::Utc::now() + chrono::Duration::days(7);
    
    create_refresh_token(&pool, user.id, &token_hash, expires_at, None, None).await.unwrap();
    
    // Revoke token
    let result = revoke_refresh_token(&pool, &token_hash, None).await;
    assert!(result.is_ok());
    
    // Try to retrieve revoked token
    let retrieved = get_refresh_token(&pool, &token_hash).await;
    assert!(retrieved.is_err());
    
    cleanup_test_user(&pool, &username).await;
}

// ============================================================================
// USER PROFILE TESTS
// ============================================================================

#[tokio::test]
async fn test_user_profile_creation() {
    let pool = setup_test_db().await;
    let username = format!("testuser_{}", Uuid::new_v4());
    let email = format!("{}@test.com", username);
    let password_hash = hash_password("TestPass123!").unwrap();
    
    let user = create_user(&pool, &username, &email, &password_hash, None).await.unwrap();
    
    let profile = upsert_user_profile(
        &pool,
        user.id,
        Some("https://avatar.url/test.jpg"),
        Some("Test bio"),
        Some("America/New_York"),
        Some("en"),
        Some(serde_json::json!({"theme": "dark"})),
    ).await;
    
    assert!(profile.is_ok());
    let profile = profile.unwrap();
    
    assert_eq!(profile.avatar_url, Some("https://avatar.url/test.jpg".to_string()));
    assert_eq!(profile.bio, Some("Test bio".to_string()));
    assert_eq!(profile.timezone, "America/New_York");
    assert_eq!(profile.language, "en");
    
    cleanup_test_user(&pool, &username).await;
}

// ============================================================================
// PASSWORD RESET TESTS
// ============================================================================

#[tokio::test]
async fn test_password_reset_flow() {
    let pool = setup_test_db().await;
    let username = format!("testuser_{}", Uuid::new_v4());
    let email = format!("{}@test.com", username);
    let old_password = "OldPass123!";
    let old_password_hash = hash_password(old_password).unwrap();
    
    let user = create_user(&pool, &username, &email, &old_password_hash, None).await.unwrap();
    
    // Verify old password works
    assert!(verify_password(old_password, &user.password_hash).unwrap());
    
    // Create reset token
    let token = format!("reset_token_{}", Uuid::new_v4());
    let token_hash = format!("{:x}", sha2::Sha256::digest(token.as_bytes()));
    let expires_at = chrono::Utc::now() + chrono::Duration::hours(1);
    
    create_password_reset_token(&pool, user.id, &token_hash, expires_at, None).await.unwrap();
    
    // Use reset token to change password
    let new_password = "NewPass123!";
    let new_password_hash = hash_password(new_password).unwrap();
    
    let result = use_password_reset_token(&pool, &token_hash, &new_password_hash).await;
    assert!(result.is_ok());
    
    // Verify new password works and old doesn't
    let updated_user = get_user_by_id(&pool, user.id).await.unwrap();
    assert!(verify_password(new_password, &updated_user.password_hash).unwrap());
    assert!(!verify_password(old_password, &updated_user.password_hash).unwrap());
    
    cleanup_test_user(&pool, &username).await;
}
