#!/bin/bash

# Phase 6 Setup Script
# This script sets up the database for Phase 6 authentication system

set -e  # Exit on error

echo "=========================================="
echo "Phase 6: User Management Setup"
echo "=========================================="
echo ""

# Check if DATABASE_URL is set
if [ -z "$DATABASE_URL" ]; then
    echo "⚠️  DATABASE_URL not set, using default"
    export DATABASE_URL="postgres://epic:epic@localhost:5432/epic_rag"
fi

echo "✓ Database URL: $DATABASE_URL"
echo ""

# Check if database is running
echo "Checking database connection..."
if ! psql "$DATABASE_URL" -c "SELECT 1;" > /dev/null 2>&1; then
    echo "❌ Cannot connect to database at $DATABASE_URL"
    echo ""
    echo "Please ensure PostgreSQL is running:"
    echo "  docker run -d --name epic-rag-postgres \\"
    echo "    -e POSTGRES_DB=epic_rag \\"
    echo "    -e POSTGRES_USER=epic \\"
    echo "    -e POSTGRES_PASSWORD=epic \\"
    echo "    -p 5432:5432 postgres:14"
    exit 1
fi

echo "✓ Database connection successful"
echo ""

# Install sqlx-cli if not available
if ! command -v sqlx &> /dev/null; then
    echo "Installing sqlx-cli..."
    cargo install sqlx-cli --no-default-features --features rustls,postgres
    echo "✓ sqlx-cli installed"
else
    echo "✓ sqlx-cli already installed"
fi
echo ""

# Run migrations
echo "Running database migrations..."
cd "$(dirname "$0")"
sqlx migrate run

if [ $? -eq 0 ]; then
    echo "✓ Migrations completed successfully"
else
    echo "❌ Migration failed"
    exit 1
fi
echo ""

# Verify tables
echo "Verifying Phase 6 tables..."
TABLES=$(psql "$DATABASE_URL" -t -c "
    SELECT table_name 
    FROM information_schema.tables 
    WHERE table_schema = 'public' 
    AND table_name IN ('users', 'roles', 'permissions', 'user_roles', 'role_permissions', 'refresh_tokens', 'email_verification_tokens', 'password_reset_tokens', 'user_profiles', 'audit_logs')
    ORDER BY table_name;
")

EXPECTED_TABLES=("audit_logs" "email_verification_tokens" "password_reset_tokens" "permissions" "refresh_tokens" "role_permissions" "roles" "user_profiles" "user_roles" "users")
FOUND_COUNT=$(echo "$TABLES" | tr -d ' ' | grep -c "^[a-z]")

if [ "$FOUND_COUNT" -eq "${#EXPECTED_TABLES[@]}" ]; then
    echo "✓ All 10 Phase 6 tables created successfully"
    echo ""
    echo "Tables:"
    for table in "${EXPECTED_TABLES[@]}"; do
        echo "  • $table"
    done
else
    echo "⚠️  Expected ${#EXPECTED_TABLES[@]} tables, found $FOUND_COUNT"
fi
echo ""

# Verify seed data
echo "Verifying seed data..."
ROLE_COUNT=$(psql "$DATABASE_URL" -t -c "SELECT COUNT(*) FROM roles;")
PERM_COUNT=$(psql "$DATABASE_URL" -t -c "SELECT COUNT(*) FROM permissions;")

echo "  • Roles: $ROLE_COUNT (expected: 4)"
echo "  • Permissions: $PERM_COUNT (expected: 14)"
echo ""

if [ "$ROLE_COUNT" -ge 4 ] && [ "$PERM_COUNT" -ge 14 ]; then
    echo "✓ Seed data verified"
else
    echo "⚠️  Seed data may be incomplete"
fi
echo ""

# Show next steps
echo "=========================================="
echo "✅ Phase 6 Setup Complete!"
echo "=========================================="
echo ""
echo "Next steps:"
echo ""
echo "1. Build the gateway:"
echo "   cd gateway && cargo build --release"
echo ""
echo "2. Run tests:"
echo "   cargo test"
echo ""
echo "3. Start the gateway:"
echo "   cargo run --release"
echo ""
echo "4. Test authentication:"
echo "   curl -X POST http://localhost:8080/api/v1/auth/register \\"
echo "     -H 'Content-Type: application/json' \\"
echo "     -d '{\"username\":\"testuser\",\"email\":\"test@example.com\",\"password\":\"TestPass123!\"}'"
echo ""
echo "For more information, see PHASE_6_IMPLEMENTATION.md"
echo ""
