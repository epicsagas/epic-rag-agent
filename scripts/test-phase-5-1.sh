#!/bin/bash

# Phase 5.1 Backend Test Script
# Tests all API endpoints and WebSocket functionality

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
BASE_URL="http://localhost:8080"
GATEWAY_URL="$BASE_URL"

# Test results
TESTS_PASSED=0
TESTS_FAILED=0

# Helper functions
print_header() {
    echo -e "\n${BLUE}===================================================${NC}"
    echo -e "${BLUE}$1${NC}"
    echo -e "${BLUE}===================================================${NC}\n"
}

print_test() {
    echo -e "${YELLOW}TEST:${NC} $1"
}

print_success() {
    echo -e "${GREEN}✓ PASS:${NC} $1"
    ((TESTS_PASSED++))
}

print_failure() {
    echo -e "${RED}✗ FAIL:${NC} $1"
    ((TESTS_FAILED++))
}

print_info() {
    echo -e "${BLUE}ℹ INFO:${NC} $1"
}

# Check if service is running
check_service() {
    local url=$1
    local name=$2

    print_test "Checking if $name is running..."

    if curl -s -f "$url" > /dev/null 2>&1; then
        print_success "$name is running"
        return 0
    else
        print_failure "$name is not running at $url"
        return 1
    fi
}

# Test API endpoint
test_endpoint() {
    local method=$1
    local endpoint=$2
    local data=$3
    local description=$4
    local expected_status=${5:-200}

    print_test "$description"

    local url="$GATEWAY_URL$endpoint"
    local response
    local status

    if [ "$method" = "GET" ]; then
        response=$(curl -s -w "\n%{http_code}" -X GET "$url" \
            -H "Authorization: Bearer $TOKEN" 2>&1)
    elif [ "$method" = "POST" ]; then
        response=$(curl -s -w "\n%{http_code}" -X POST "$url" \
            -H "Authorization: Bearer $TOKEN" \
            -H "Content-Type: application/json" \
            -d "$data" 2>&1)
    elif [ "$method" = "PUT" ]; then
        response=$(curl -s -w "\n%{http_code}" -X PUT "$url" \
            -H "Authorization: Bearer $TOKEN" \
            -H "Content-Type: application/json" \
            -d "$data" 2>&1)
    elif [ "$method" = "DELETE" ]; then
        response=$(curl -s -w "\n%{http_code}" -X DELETE "$url" \
            -H "Authorization: Bearer $TOKEN" 2>&1)
    fi

    status=$(echo "$response" | tail -n1)
    body=$(echo "$response" | head -n-1)

    if [ "$status" = "$expected_status" ] || [ "$status" = "200" ] || [ "$status" = "201" ] || [ "$status" = "202" ]; then
        print_success "$description (Status: $status)"
        echo "$body"
        return 0
    else
        print_failure "$description (Expected: $expected_status, Got: $status)"
        echo "Response: $body"
        return 1
    fi
}

# Main test execution
print_header "PHASE 5.1 BACKEND TEST SUITE"

# Step 1: Check prerequisites
print_header "1. Checking Prerequisites"

print_test "Checking Docker..."
if command -v docker &> /dev/null; then
    print_success "Docker is installed"
else
    print_failure "Docker is not installed"
    exit 1
fi

print_test "Checking Docker Compose..."
if command -v docker-compose &> /dev/null || docker compose version &> /dev/null; then
    print_success "Docker Compose is available"
else
    print_failure "Docker Compose is not available"
    exit 1
fi

print_test "Checking curl..."
if command -v curl &> /dev/null; then
    print_success "curl is installed"
else
    print_failure "curl is not installed"
    exit 1
fi

# Step 2: Check services
print_header "2. Checking Services"

check_service "$GATEWAY_URL/health" "Gateway"
check_service "http://localhost:5432" "PostgreSQL" || print_info "PostgreSQL check via pg_isready may be needed"
check_service "http://localhost:9200" "Elasticsearch"
check_service "http://localhost:6333" "Qdrant"

# Step 3: Get authentication token
print_header "3. Authentication"

print_test "Getting JWT token..."
LOGIN_RESPONSE=$(curl -s -X POST "$GATEWAY_URL/auth/login" \
    -H "Content-Type: application/json" \
    -d '{"username":"admin","password":"admin"}' 2>&1)

TOKEN=$(echo "$LOGIN_RESPONSE" | grep -o '"token":"[^"]*"' | cut -d'"' -f4)

if [ -n "$TOKEN" ]; then
    print_success "JWT token obtained"
    print_info "Token: ${TOKEN:0:20}..."
else
    print_failure "Failed to obtain JWT token"
    echo "Response: $LOGIN_RESPONSE"
    exit 1
fi

# Step 4: Test Conversations API
print_header "4. Testing Conversations API"

# Create conversation
CONV_RESPONSE=$(test_endpoint "POST" "/api/v1/conversations" \
    '{"title":"Test Conversation","context":{"test":true}}' \
    "Create conversation" "201")

CONV_ID=$(echo "$CONV_RESPONSE" | grep -o '"conversation_id":"[^"]*"' | cut -d'"' -f4)

if [ -n "$CONV_ID" ]; then
    print_info "Conversation ID: $CONV_ID"
else
    print_failure "Failed to extract conversation ID"
fi

# List conversations
test_endpoint "GET" "/api/v1/conversations?page=1&limit=10" "" \
    "List conversations" "200"

# Get conversation details
if [ -n "$CONV_ID" ]; then
    test_endpoint "GET" "/api/v1/conversations/$CONV_ID" "" \
        "Get conversation details" "200"
fi

# Step 5: Test Documents API
print_header "5. Testing Documents API"

# Create test file
TEST_FILE="/tmp/test-doc-$$.txt"
echo "This is a test document for Phase 5.1 testing" > "$TEST_FILE"

# Upload document
print_test "Upload document"
DOC_RESPONSE=$(curl -s -X POST "$GATEWAY_URL/api/v1/documents" \
    -H "Authorization: Bearer $TOKEN" \
    -F "file=@$TEST_FILE" \
    -F "title=Test Document" \
    -F "description=Testing Phase 5.1" \
    -F "tags=test,phase5" 2>&1)

DOC_ID=$(echo "$DOC_RESPONSE" | grep -o '"job_id":"[^"]*"' | cut -d'"' -f4)

if [ -n "$DOC_ID" ]; then
    print_success "Document uploaded (ID: $DOC_ID)"
else
    print_failure "Document upload failed"
    echo "Response: $DOC_RESPONSE"
fi

# Clean up test file
rm -f "$TEST_FILE"

# List documents
test_endpoint "GET" "/api/v1/documents?page=1&limit=10" "" \
    "List documents" "200"

# Get document details
if [ -n "$DOC_ID" ]; then
    test_endpoint "GET" "/api/v1/documents/$DOC_ID" "" \
        "Get document details" "200"

    test_endpoint "GET" "/api/v1/documents/$DOC_ID/status" "" \
        "Get document status" "200"
fi

# Step 6: Test Config API
print_header "6. Testing Config API"

test_endpoint "GET" "/api/v1/config/rag" "" \
    "Get RAG config" "200"

test_endpoint "PUT" "/api/v1/config/rag" \
    '{"retrieval":{"max_results":7,"similarity_threshold":0.75}}' \
    "Update RAG config" "200"

# Step 7: Test Analytics API
print_header "7. Testing Analytics API"

test_endpoint "GET" "/api/v1/analytics/usage?start_date=2025-11-01&end_date=2025-11-02" "" \
    "Get usage analytics" "200"

if [ -n "$CONV_ID" ]; then
    test_endpoint "GET" "/api/v1/analytics/quality/$CONV_ID" "" \
        "Get quality metrics" "200"
fi

# Step 8: Test Metrics Endpoint
print_header "8. Testing Metrics Endpoint"

print_test "Get Prometheus metrics"
METRICS_RESPONSE=$(curl -s "$GATEWAY_URL/metrics" 2>&1)

if echo "$METRICS_RESPONSE" | grep -q "http_requests_total"; then
    print_success "Prometheus metrics available"
else
    print_failure "Prometheus metrics not found"
fi

# Step 9: Cleanup
print_header "9. Cleanup"

# Delete conversation
if [ -n "$CONV_ID" ]; then
    test_endpoint "DELETE" "/api/v1/conversations/$CONV_ID" "" \
        "Delete conversation" "204"
fi

# Delete document
if [ -n "$DOC_ID" ]; then
    test_endpoint "DELETE" "/api/v1/documents/$DOC_ID" "" \
        "Delete document" "200"
fi

# Final summary
print_header "TEST SUMMARY"

TOTAL_TESTS=$((TESTS_PASSED + TESTS_FAILED))
SUCCESS_RATE=$((TESTS_PASSED * 100 / TOTAL_TESTS))

echo -e "${GREEN}Tests Passed: $TESTS_PASSED${NC}"
echo -e "${RED}Tests Failed: $TESTS_FAILED${NC}"
echo -e "Total Tests: $TOTAL_TESTS"
echo -e "Success Rate: ${SUCCESS_RATE}%"

if [ $TESTS_FAILED -eq 0 ]; then
    echo -e "\n${GREEN}🎉 ALL TESTS PASSED! Phase 5.1 backend is working correctly.${NC}\n"
    exit 0
else
    echo -e "\n${RED}⚠️  SOME TESTS FAILED. Please review the failures above.${NC}\n"
    exit 1
fi
