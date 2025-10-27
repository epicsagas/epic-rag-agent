"""Qdrant connector for vector similarity search."""

import logging
from typing import List, Optional

from langchain_openai import OpenAIEmbeddings
from qdrant_client import AsyncQdrantClient
from qdrant_client.http import models as qdrant_models
from qdrant_client.http.exceptions import UnexpectedResponse

from ..models.schemas import Document

logger = logging.getLogger(__name__)


class QdrantConnector:
    """Qdrant client for vector similarity search operations."""

    def __init__(self, url: str, collection_name: str, api_key: str) -> None:
        """Initialize Qdrant connector.

        Args:
            url: Qdrant server URL
            collection_name: Collection name for vector storage
            api_key: OpenAI API key for embeddings
        """
        self.url = url
        self.collection_name = collection_name
        self.client: Optional[AsyncQdrantClient] = None
        self.embeddings = OpenAIEmbeddings(openai_api_key=api_key)

    async def connect(self) -> None:
        """Establish connection to Qdrant server."""
        try:
            self.client = AsyncQdrantClient(url=self.url)
            # Verify connection
            collections = await self.client.get_collections()
            logger.info(f"Connected to Qdrant at {self.url}")
            logger.debug(f"Available collections: {collections}")
        except UnexpectedResponse as e:
            logger.error(f"Failed to connect to Qdrant: {e}")
            raise

    async def disconnect(self) -> None:
        """Close Qdrant connection."""
        if self.client:
            await self.client.close()
            logger.info("Disconnected from Qdrant")

    async def search(self, query: str, top_k: int = 10) -> List[Document]:
        """Perform vector similarity search.

        Args:
            query: Search query text
            top_k: Number of results to retrieve

        Returns:
            List of Document objects with similarity scores
        """
        if not self.client:
            raise RuntimeError("Qdrant client not connected")

        try:
            # Generate query embedding
            query_vector = await self.embeddings.aembed_query(query)

            # Perform vector search
            results = await self.client.search(
                collection_name=self.collection_name,
                query_vector=query_vector,
                limit=top_k,
            )

            documents = []
            for result in results:
                doc = Document(
                    id=str(result.id),
                    content=result.payload.get("content", ""),
                    metadata=result.payload.get("metadata", {}),
                    score=result.score,
                )
                documents.append(doc)

            logger.info(f"Vector search returned {len(documents)} results")
            return documents

        except Exception as e:
            logger.error(f"Qdrant search failed: {e}")
            return []

    async def upsert_document(self, document: Document) -> bool:
        """Upsert a document with its embedding.

        Args:
            document: Document to store

        Returns:
            True if upsert succeeded, False otherwise
        """
        if not self.client:
            raise RuntimeError("Qdrant client not connected")

        try:
            # Generate embedding
            embedding = await self.embeddings.aembed_query(document.content)

            # Upsert point
            await self.client.upsert(
                collection_name=self.collection_name,
                points=[
                    qdrant_models.PointStruct(
                        id=document.id,
                        vector=embedding,
                        payload={
                            "content": document.content,
                            "metadata": document.metadata,
                        },
                    )
                ],
            )
            logger.info(f"Upserted document {document.id} to Qdrant")
            return True

        except Exception as e:
            logger.error(f"Failed to upsert document {document.id}: {e}")
            return False

    async def create_collection(self, vector_size: int = 1536) -> bool:
        """Create collection if it doesn't exist.

        Args:
            vector_size: Embedding vector dimension (default: 1536 for OpenAI)

        Returns:
            True if collection exists/created, False otherwise
        """
        if not self.client:
            raise RuntimeError("Qdrant client not connected")

        try:
            collections = await self.client.get_collections()
            existing = [c.name for c in collections.collections]

            if self.collection_name not in existing:
                await self.client.create_collection(
                    collection_name=self.collection_name,
                    vectors_config=qdrant_models.VectorParams(
                        size=vector_size,
                        distance=qdrant_models.Distance.COSINE,
                    ),
                )
                logger.info(f"Created collection {self.collection_name}")
            else:
                logger.info(f"Collection {self.collection_name} already exists")

            return True

        except Exception as e:
            logger.error(f"Failed to create collection: {e}")
            return False

    async def health_check(self) -> bool:
        """Check Qdrant server health.

        Returns:
            True if server is healthy, False otherwise
        """
        if not self.client:
            return False

        try:
            await self.client.get_collections()
            return True
        except Exception:
            return False
