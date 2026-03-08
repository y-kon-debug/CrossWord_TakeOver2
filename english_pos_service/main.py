from fastapi import FastAPI, HTTPException
import spacy
from models import TextRequest, TokenResponse, Token, Position
from typing import Dict, List
import logging

# Configure logging
logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)

app = FastAPI(title="English POS Tagging Service", version="1.0.0")

# Load spaCy model
try:
    nlp = spacy.load("en_core_web_sm")
    logger.info("Successfully loaded en_core_web_sm model")
except OSError:
    logger.error("Failed to load en_core_web_sm model. Please install it with: python -m spacy download en_core_web_sm")
    nlp = None


def is_meaningful_english_noun(word: str) -> bool:
    """Filter out meaningless English nouns similar to Japanese filtering logic."""
    word_lower = word.lower().strip()

    # Filter out empty or very short words
    if len(word_lower) < 2:
        return False

    # Filter out purely punctuation
    if all(c.isspace() or not c.isalnum() for c in word_lower):
        return False

    # Filter out common meaningless nouns (similar to Japanese approach)
    meaningless_nouns = {
        "thing", "something", "anything", "nothing", "everything",
        "someone", "anyone", "everyone", "no one",
        "somewhere", "anywhere", "everywhere", "nowhere",
        "time", "way", "lot", "bit", "part", "place",
        "stuff", "things", "people", "person"
    }

    if word_lower in meaningless_nouns:
        return False

    return True


@app.post("/tokenize")
async def tokenize_english(request: TextRequest) -> TokenResponse:
    """Extract noun tokens from English text using spaCy POS tagging."""
    if nlp is None:
        raise HTTPException(status_code=500, detail="spaCy model not loaded")

    if not request.text.strip():
        return TokenResponse(tokens=[])

    try:
        # Process text with spaCy
        doc = nlp(request.text)

        # Track word occurrences
        word_positions: Dict[str, Dict] = {}

        for token in doc:
            # Check if token is a noun and meaningful
            if token.pos_ == "NOUN" and is_meaningful_english_noun(token.text):
                word = token.text.lower()
                lemma = token.lemma_.lower()

                # Use word as key for deduplication
                if word not in word_positions:
                    word_positions[word] = {
                        "word": word,
                        "katakana": lemma,  # Use lemma as "reading" equivalent
                        "positions": [],
                    }

                # Add position information
                word_positions[word]["positions"].append(Position(
                    char_start=token.idx,
                    char_end=token.idx + len(token.text),
                    byte_start=token.idx,  # ASCII assumption for simplicity
                    byte_end=token.idx + len(token.text)
                ))

        # Convert to Token objects
        tokens = []
        for word_data in word_positions.values():
            token = Token(
                word=word_data["word"],
                katakana=word_data["katakana"],
                positions=word_data["positions"],
                count=len(word_data["positions"])
            )
            tokens.append(token)

        logger.info(f"Processed text with {len(doc)} tokens, found {len(tokens)} meaningful nouns")
        return TokenResponse(tokens=tokens)

    except Exception as e:
        logger.error(f"Error processing text: {str(e)}")
        raise HTTPException(status_code=500, detail=f"Processing error: {str(e)}")


@app.get("/health")
async def health_check():
    """Health check endpoint."""
    model_status = "loaded" if nlp is not None else "not_loaded"
    return {"status": "ok", "spacy_model": model_status}


@app.get("/")
async def root():
    """Root endpoint with service information."""
    return {
        "service": "English POS Tagging Service",
        "version": "1.0.0",
        "endpoints": {
            "POST /tokenize": "Extract noun tokens from English text",
            "GET /health": "Health check",
            "GET /": "This information"
        }
    }


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8001)
