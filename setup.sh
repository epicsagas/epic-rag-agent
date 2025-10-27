#!/bin/bash
# Epic RAG Agent - Phase 1 Setup Script

set -e  # Exit on error

echo "🚀 Epic RAG Agent - Phase 1 Setup"
echo "=================================="
echo ""

# Color codes for output
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Check if Poetry is installed
echo "📦 Checking dependencies..."
if ! command -v poetry &> /dev/null; then
    echo -e "${RED}❌ Poetry is not installed${NC}"
    echo "Install Poetry: https://python-poetry.org/docs/#installation"
    echo "Or run: curl -sSL https://install.python-poetry.org | python3 -"
    exit 1
fi
echo -e "${GREEN}✓ Poetry found${NC}"

# Check if Docker is installed
if ! command -v docker &> /dev/null; then
    echo -e "${RED}❌ Docker is not installed${NC}"
    echo "Install Docker: https://docs.docker.com/get-docker/"
    exit 1
fi
echo -e "${GREEN}✓ Docker found${NC}"

# Check if Docker Compose is installed
if ! command -v docker-compose &> /dev/null; then
    echo -e "${RED}❌ Docker Compose is not installed${NC}"
    echo "Install Docker Compose: https://docs.docker.com/compose/install/"
    exit 1
fi
echo -e "${GREEN}✓ Docker Compose found${NC}"

echo ""

# Create .env if it doesn't exist
if [ ! -f .env ]; then
    echo "📝 Creating .env file from template..."
    cp .env.example .env
    echo -e "${YELLOW}⚠️  Please edit .env and add your OPENAI_API_KEY${NC}"
    echo ""
fi

# Install Python dependencies
echo "📚 Installing Python dependencies..."
cd agent
poetry install --no-interaction
echo -e "${GREEN}✓ Dependencies installed${NC}"
cd ..
echo ""

# Start Docker services
echo "🐳 Starting Docker services (Elasticsearch + Qdrant)..."
docker-compose up -d
echo -e "${GREEN}✓ Services started${NC}"
echo ""

# Wait for services to be healthy
echo "⏳ Waiting for services to be ready..."
sleep 10

# Check Elasticsearch
echo "Checking Elasticsearch..."
if curl -sf http://localhost:9200/_cluster/health > /dev/null 2>&1; then
    echo -e "${GREEN}✓ Elasticsearch is ready${NC}"
else
    echo -e "${YELLOW}⚠️  Elasticsearch is still starting... (may take a minute)${NC}"
fi

# Check Qdrant
echo "Checking Qdrant..."
if curl -sf http://localhost:6333/collections > /dev/null 2>&1; then
    echo -e "${GREEN}✓ Qdrant is ready${NC}"
else
    echo -e "${YELLOW}⚠️  Qdrant is still starting... (may take a minute)${NC}"
fi

echo ""
echo "✨ Setup Complete!"
echo ""
echo "Next Steps:"
echo "==========="
echo ""
echo "1. Configure your OpenAI API key:"
echo "   ${YELLOW}Edit .env and add: OPENAI_API_KEY=sk-...${NC}"
echo ""
echo "2. Run the agent:"
echo "   ${GREEN}make run-dev${NC}"
echo ""
echo "3. Test the API:"
echo "   Visit: ${GREEN}http://localhost:8000/docs${NC}"
echo "   Or run: ${GREEN}make query-test${NC}"
echo ""
echo "4. View logs:"
echo "   ${GREEN}make docker-logs${NC}"
echo ""
echo "Development Commands:"
echo "===================="
echo "  make help         - Show all available commands"
echo "  make test         - Run test suite"
echo "  make lint         - Run linting"
echo "  make docker-down  - Stop services"
echo ""
echo "Happy coding! 🎉"
