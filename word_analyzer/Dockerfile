# syntax=docker/dockerfile:1
# word_analyzer（Rust/axum + vibrato 形態素解析）のコンテナイメージ。
# ビルドコンテキストは word_analyzer/（単体クレート）。
# 辞書 system.dic（UniDic, 約47MB）はリポジトリ同梱なのでそのまま入れる。

FROM rust:1-bookworm AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates libssl3 \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/word_analyzer /usr/local/bin/word_analyzer
# 形態素解析辞書（同梱の UniDic）
COPY system.dic /app/system.dic
ENV DICT_PATH=/app/system.dic
ENV PORT=3000
EXPOSE 3000
CMD ["word_analyzer"]
