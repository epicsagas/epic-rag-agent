"""Elasticsearch connector for BM25 keyword search."""

import logging
from typing import List, Optional

from elasticsearch import AsyncElasticsearch
from elasticsearch.exceptions import ElasticsearchException

from ..models.schemas import Document

logger = logging.getLogger(__name__)


class ElasticsearchConnector:
    """Elasticsearch client for BM25 keyword search operations."""

    def __init__(self, url: str, index_name: str) -> None:
        """Initialize Elasticsearch connector.

        Args:
            url: Elasticsearch cluster URL
            index_name: Index name for document storage
        """
        self.url = url
        self.index_name = index_name
        self.client: Optional[AsyncElasticsearch] = None

    async def connect(self) -> None:
        """Establish connection to Elasticsearch cluster."""
        try:
            self.client = AsyncElasticsearch([self.url])
            await self.client.info()
            logger.info(f"Connected to Elasticsearch at {self.url}")
        except ElasticsearchException as e:
            logger.error(f"Failed to connect to Elasticsearch: {e}")
            raise

    async def disconnect(self) -> None:
        """Close Elasticsearch connection."""
        if self.client:
            await self.client.close()
            logger.info("Disconnected from Elasticsearch")

    async def search(self, query: str, top_k: int = 10) -> List[Document]:
        """Perform BM25 keyword search.

        Args:
            query: Search query text
            top_k: Number of results to retrieve

        Returns:
            List of Document objects with BM25 scores
        """
        if not self.client:
            raise RuntimeError("Elasticsearch client not connected")

        try:
            response = await self.client.search(
                index=self.index_name,
                body={
                    "query": {
                        "multi_match": {
                            "query": query,
                            "fields": ["content", "metadata.title"],
                            "type": "best_fields",
                        }
                    },
                    "size": top_k,
                },
            )

            documents = []
            for hit in response["hits"]["hits"]:
                doc = Document(
                    id=hit["_id"],
                    content=hit["_source"].get("content", ""),
                    metadata=hit["_source"].get("metadata", {}),
                    score=hit["_score"],
                )
                documents.append(doc)

            logger.info(f"BM25 search returned {len(documents)} results")
            return documents

        except ElasticsearchException as e:
            logger.error(f"Elasticsearch search failed: {e}")
            return []

    async def index_document(self, document: Document) -> bool:
        """Index a single document.

        Args:
            document: Document to index

        Returns:
            True if indexing succeeded, False otherwise
        """
        if not self.client:
            raise RuntimeError("Elasticsearch client not connected")

        try:
            await self.client.index(
                index=self.index_name,
                id=document.id,
                body={
                    "content": document.content,
                    "metadata": document.metadata,
                },
            )
            logger.info(f"Indexed document {document.id}")
            return True

        except ElasticsearchException as e:
            logger.error(f"Failed to index document {document.id}: {e}")
            return False

    async def health_check(self) -> bool:
        """Check Elasticsearch cluster health.

        Returns:
            True if cluster is healthy, False otherwise
        """
        if not self.client:
            return False

        try:
            await self.client.cluster.health(wait_for_status="yellow")
            return True
        except ElasticsearchException:
            return False
