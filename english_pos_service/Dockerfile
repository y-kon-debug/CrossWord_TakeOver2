# syntax=docker/dockerfile:1
# english_pos_service（Python/FastAPI + spaCy）のコンテナイメージ。
# 英語パズル生成時にのみ使われる（日本語のみなら起動していなくても実害は小さい）。
FROM python:3.11-slim
WORKDIR /app
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt \
    && python -m spacy download en_core_web_sm
COPY . .
EXPOSE 8001
CMD ["uvicorn", "main:app", "--host", "0.0.0.0", "--port", "8001"]
