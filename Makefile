.PHONY: help install dev-install test lint format docker-up docker-down docker-logs clean

help: ## Show this help message
	@echo "Epic RAG Agent - Phase 1 Development Commands"
	@echo ""
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-20s\033[0m %s\n", $$1, $$2}'

install: ## Install dependencies with Poetry
	cd agent && poetry install

dev-install: ## Install dependencies including dev tools
	cd agent && poetry install --with dev

test: ## Run test suite
	cd agent && poetry run pytest -v

test-cov: ## Run tests with coverage report
	cd agent && poetry run pytest --cov=src --cov-report=html --cov-report=term

lint: ## Run linting checks
	cd agent && poetry run ruff check src tests
	cd agent && poetry run mypy src

format: ## Format code with black and ruff
	cd agent && poetry run black src tests
	cd agent && poetry run ruff check --fix src tests

docker-up: ## Start all services with Docker Compose
	docker-compose up -d

docker-down: ## Stop all services
	docker-compose down

docker-logs: ## Show logs from all services
	docker-compose logs -f

docker-build: ## Build Docker images
	docker-compose build

docker-restart: ## Restart all services
	docker-compose restart

clean: ## Clean up temporary files and caches
	find . -type d -name "__pycache__" -exec rm -rf {} +
	find . -type d -name ".pytest_cache" -exec rm -rf {} +
	find . -type d -name ".mypy_cache" -exec rm -rf {} +
	find . -type d -name "*.egg-info" -exec rm -rf {} +
	find . -type f -name "*.pyc" -delete
	rm -rf agent/htmlcov

run-dev: ## Run agent in development mode
	cd agent && poetry run python -m uvicorn src.main:app --reload --host 0.0.0.0 --port 8000

run-prod: ## Run agent in production mode
	cd agent && poetry run python -m uvicorn src.main:app --host 0.0.0.0 --port 8000 --workers 4

health-check: ## Check service health
	curl -s http://localhost:8000/health | jq

query-test: ## Send test query to agent
	curl -X POST http://localhost:8000/ask \
		-H "Content-Type: application/json" \
		-d '{"query": "What is machine learning?", "use_hybrid_search": true}' | jq
