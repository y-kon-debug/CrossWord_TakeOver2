from pydantic import BaseModel
from typing import List


class TextRequest(BaseModel):
    text: str


class Position(BaseModel):
    char_start: int
    char_end: int
    byte_start: int
    byte_end: int


class Token(BaseModel):
    word: str
    katakana: str  # For English, this will be the lemma
    positions: List[Position]
    count: int


class TokenResponse(BaseModel):
    tokens: List[Token]
