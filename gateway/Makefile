.PHONY: help build run test clean fmt lint docker-build docker-run

help:
	@echo "Epic RAG Gateway - Available Commands:"
	@echo ""
	@echo "Development:"
	@echo "  make build        - Build the project"
	@echo "  make run          - Run in development mode"
	@echo "  make run-release  - Run in release mode"
	@echo "  make test         - Run tests"
	@echo "  make test-watch   - Run tests in watch mode"
	@echo ""
	@echo "Code Quality:"
	@echo "  make fmt          - Format code"
	@echo "  make lint         - Run Clippy linter"
	@echo "  make check        - Check code without building"
	@echo ""
	@echo "Docker:"
	@echo "  make docker-build - Build Docker image"
	@echo "  make docker-run   - Run Docker container"
	@echo ""
	@echo "Utilities:"
	@echo "  make clean        - Clean build artifacts"
	@echo "  make watch        - Watch and auto-rebuild"

build:
	cargo build

build-release:
	cargo build --release

run:
	cargo run

run-release:
	cargo run --release

test:
	cargo test

test-watch:
	cargo watch -x test

test-coverage:
	cargo tarpaulin --out Html

fmt:
	cargo fmt

lint:
	cargo clippy -- -D warnings

check:
	cargo check

watch:
	cargo watch -x run

docker-build:
	docker build -t epic-rag-gateway:latest .

docker-run:
	docker run -p 8080:8080 \
		-e JWT_SECRET=test-secret \
		-e PYTHON_AGENT_URL=http://host.docker.internal:8000 \
		epic-rag-gateway:latest

clean:
	cargo clean
	rm -rf target/
