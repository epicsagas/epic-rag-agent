"""Test data factories for generating realistic test data."""

from datetime import datetime, timedelta
from typing import Any, Dict, List, Optional
from uuid import uuid4

from src.models.schemas import Document


class DocumentFactory:
    """Factory for creating test documents."""

    @staticmethod
    def create(
        id: Optional[str] = None,
        content: Optional[str] = None,
        score: float = 0.9,
        metadata: Optional[Dict[str, Any]] = None,
    ) -> Document:
        """Create a single document with optional overrides."""
        return Document(
            id=id or str(uuid4()),
            content=content or "Sample document content about machine learning",
            score=score,
            metadata=metadata or {"source": "test.pdf", "page": 1},
        )

    @staticmethod
    def create_batch(
        count: int,
        content_template: str = "Document {i} about topic {topic}",
        topics: Optional[List[str]] = None,
    ) -> List[Document]:
        """Create a batch of documents with varying content."""
        if topics is None:
            topics = ["ML", "AI", "NLP", "CV", "RL"]

        documents = []
        for i in range(count):
            topic = topics[i % len(topics)]
            doc = DocumentFactory.create(
                id=f"doc-{i}",
                content=content_template.format(i=i, topic=topic),
                score=1.0 - (i * 0.05),  # Decreasing scores
                metadata={
                    "source": f"paper-{i}.pdf",
                    "topic": topic,
                    "page": (i % 10) + 1,
                    "created_at": (datetime.now() - timedelta(days=i)).isoformat(),
                },
            )
            documents.append(doc)

        return documents

    @staticmethod
    def create_ml_papers(count: int = 5) -> List[Document]:
        """Create documents simulating ML research papers."""
        titles = [
            "Attention Is All You Need",
            "BERT: Pre-training of Deep Bidirectional Transformers",
            "Deep Residual Learning for Image Recognition",
            "Generative Adversarial Networks",
            "Neural Machine Translation by Jointly Learning to Align and Translate",
        ]

        documents = []
        for i in range(min(count, len(titles))):
            doc = DocumentFactory.create(
                id=f"paper-{i}",
                content=f"{titles[i]}: Abstract describing the methodology and results...",
                score=0.95 - (i * 0.05),
                metadata={
                    "source": f"{titles[i].lower().replace(' ', '_')}.pdf",
                    "type": "research_paper",
                    "year": 2023 - i,
                    "citations": 1000 - (i * 100),
                },
            )
            documents.append(doc)

        return documents


class QueryFactory:
    """Factory for creating test queries."""

    @staticmethod
    def create_simple_query(topic: str = "machine learning") -> str:
        """Create a simple query."""
        return f"What is {topic}?"

    @staticmethod
    def create_complex_query() -> str:
        """Create a complex multi-part query."""
        return (
            "Explain the differences between supervised and unsupervised learning, "
            "and provide examples of when to use each approach in practice."
        )

    @staticmethod
    def create_batch_queries(count: int) -> List[str]:
        """Create a batch of diverse queries."""
        templates = [
            "What is {topic}?",
            "How does {topic} work?",
            "Explain {topic} in simple terms",
            "What are the applications of {topic}?",
            "Compare {topic1} and {topic2}",
        ]

        topics = [
            "machine learning",
            "neural networks",
            "transformers",
            "attention mechanism",
            "backpropagation",
        ]

        queries = []
        for i in range(count):
            template = templates[i % len(templates)]
            if "{topic1}" in template:
                query = template.format(
                    topic1=topics[i % len(topics)], topic2=topics[(i + 1) % len(topics)]
                )
            else:
                query = template.format(topic=topics[i % len(topics)])
            queries.append(query)

        return queries


class WorkflowResultFactory:
    """Factory for creating RAG workflow results."""

    @staticmethod
    def create_success_result(
        query: str = "test query",
        answer: str = "This is the generated answer",
        num_sources: int = 5,
    ) -> Dict[str, Any]:
        """Create a successful workflow result."""
        bm25_results = DocumentFactory.create_batch(num_sources)
        vector_results = DocumentFactory.create_batch(num_sources)
        merged_results = DocumentFactory.create_batch(num_sources)

        return {
            "query": query,
            "llm_response": answer,
            "bm25_results": [
                {
                    "content": doc.content,
                    "score": doc.score,
                    "metadata": doc.metadata,
                }
                for doc in bm25_results
            ],
            "vector_results": [
                {
                    "content": doc.content,
                    "score": doc.score,
                    "metadata": doc.metadata,
                }
                for doc in vector_results
            ],
            "merged_results": [
                {
                    "content": doc.content,
                    "score": doc.score,
                    "metadata": doc.metadata,
                }
                for doc in merged_results
            ],
        }

    @staticmethod
    def create_error_result(error_message: str = "Search failed") -> Dict[str, Any]:
        """Create a workflow result with error."""
        return {"error": error_message}


class UserFactory:
    """Factory for creating test user data (for Gateway tests)."""

    @staticmethod
    def create(
        username: Optional[str] = None,
        email: Optional[str] = None,
        password: str = "Test123!",
    ) -> Dict[str, Any]:
        """Create a test user."""
        username = username or f"user_{uuid4().hex[:8]}"
        email = email or f"{username}@test.com"

        return {
            "username": username,
            "email": email,
            "password": password,
            "full_name": f"Test User {username}",
        }

    @staticmethod
    def create_batch(count: int) -> List[Dict[str, Any]]:
        """Create a batch of test users."""
        return [UserFactory.create() for _ in range(count)]
