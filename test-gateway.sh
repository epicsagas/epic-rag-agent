#!/bin/bash

# Color codes for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}========================================${NC}"
echo -e "${BLUE}Epic RAG Gateway - Integration Test${NC}"
echo -e "${BLUE}========================================${NC}"
echo ""

# Configuration
GATEWAY_URL="http://localhost:8080"
AGENT_URL="http://localhost:8000"

# Test 1: Health Check
echo -e "${YELLOW}[1/5] Testing Health Endpoint...${NC}"
HEALTH_RESPONSE=$(curl -s -w "\n%{http_code}" $GATEWAY_URL/health)
HTTP_CODE=$(echo "$HEALTH_RESPONSE" | tail -n 1)
BODY=$(echo "$HEALTH_RESPONSE" | sed '$d')

if [ "$HTTP_CODE" -eq 200 ]; then
    echo -e "${GREEN}✓ Health check passed${NC}"
    echo -e "   Response: $BODY"
else
    echo -e "${RED}✗ Health check failed (HTTP $HTTP_CODE)${NC}"
    exit 1
fi
echo ""

# Test 2: Metrics Endpoint
echo -e "${YELLOW}[2/5] Testing Metrics Endpoint...${NC}"
METRICS_RESPONSE=$(curl -s -w "\n%{http_code}" $GATEWAY_URL/metrics)
HTTP_CODE=$(echo "$METRICS_RESPONSE" | tail -n 1)
BODY=$(echo "$METRICS_RESPONSE" | sed '$d')

if [ "$HTTP_CODE" -eq 200 ]; then
    echo -e "${GREEN}✓ Metrics endpoint accessible${NC}"
    echo -e "   Response: $BODY"
else
    echo -e "${RED}✗ Metrics endpoint failed (HTTP $HTTP_CODE)${NC}"
    exit 1
fi
echo ""

# Test 3: Authentication
echo -e "${YELLOW}[3/5] Testing Authentication...${NC}"
AUTH_RESPONSE=$(curl -s -w "\n%{http_code}" -X POST $GATEWAY_URL/auth/login \
    -H "Content-Type: application/json" \
    -d '{"username":"testuser","password":"testpass"}')
HTTP_CODE=$(echo "$AUTH_RESPONSE" | tail -n 1)
BODY=$(echo "$AUTH_RESPONSE" | sed '$d')

if [ "$HTTP_CODE" -eq 200 ]; then
    echo -e "${GREEN}✓ Authentication successful${NC}"
    TOKEN=$(echo "$BODY" | grep -o '"token":"[^"]*' | sed 's/"token":"//')
    echo -e "   Token: ${TOKEN:0:50}..."
else
    echo -e "${RED}✗ Authentication failed (HTTP $HTTP_CODE)${NC}"
    exit 1
fi
echo ""

# Test 4: Unauthorized Access
echo -e "${YELLOW}[4/5] Testing Unauthorized Access Protection...${NC}"
UNAUTH_RESPONSE=$(curl -s -w "\n%{http_code}" -X POST $GATEWAY_URL/ask \
    -H "Content-Type: application/json" \
    -d '{"query":"test"}')
HTTP_CODE=$(echo "$UNAUTH_RESPONSE" | tail -n 1)

if [ "$HTTP_CODE" -eq 401 ]; then
    echo -e "${GREEN}✓ Unauthorized access properly blocked${NC}"
else
    echo -e "${RED}✗ Should block unauthorized access (got HTTP $HTTP_CODE)${NC}"
    exit 1
fi
echo ""

# Test 5: Authorized Request (if Python agent is running)
echo -e "${YELLOW}[5/5] Testing Authorized Request to /ask...${NC}"
ASK_RESPONSE=$(curl -s -w "\n%{http_code}" -X POST $GATEWAY_URL/ask \
    -H "Content-Type: application/json" \
    -H "Authorization: Bearer $TOKEN" \
    -d '{"query":"What is RAG?","use_hybrid_search":true,"top_k":5}')
HTTP_CODE=$(echo "$ASK_RESPONSE" | tail -n 1)
BODY=$(echo "$ASK_RESPONSE" | sed '$d')

if [ "$HTTP_CODE" -eq 200 ]; then
    echo -e "${GREEN}✓ Authorized request successful${NC}"
    echo -e "   Response preview: $(echo "$BODY" | head -c 100)..."
elif [ "$HTTP_CODE" -eq 502 ] || [ "$HTTP_CODE" -eq 503 ]; then
    echo -e "${YELLOW}⚠ Python agent not available (HTTP $HTTP_CODE)${NC}"
    echo -e "   This is expected if the Python agent is not running"
else
    echo -e "${RED}✗ Authorized request failed (HTTP $HTTP_CODE)${NC}"
    echo -e "   Response: $BODY"
fi
echo ""

# Summary
echo -e "${BLUE}========================================${NC}"
echo -e "${GREEN}✓ Gateway Integration Tests Complete${NC}"
echo -e "${BLUE}========================================${NC}"
echo ""
echo -e "Next steps:"
echo -e "  1. Start Python agent: ${YELLOW}cd agent && make run-dev${NC}"
echo -e "  2. Re-run this test to verify full integration"
echo -e "  3. View gateway logs: ${YELLOW}docker-compose logs -f gateway${NC}"
echo ""
