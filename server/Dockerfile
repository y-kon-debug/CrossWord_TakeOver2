# syntax=docker/dockerfile:1
# server（Rust/axum）のコンテナイメージ。
# ★ビルドコンテキストはリポジトリルート。server は ../common_models /
#   ../crossword_generator / ../pdf-text-extractor を path 依存するため、
#   それらも同じコンテキストに含める必要がある（compose 側で context: . を指定）。

FROM rust:1-bookworm AS builder
WORKDIR /app
# path 依存のクレートごとコピー（※他に path 依存が増えたらここに追記）
COPY common_models ./common_models
COPY crossword_generator ./crossword_generator
COPY pdf-text-extractor ./pdf-text-extractor
COPY server ./server
WORKDIR /app/server
RUN cargo build --release

FROM debian:bookworm-slim
# pdftotext(PDF抽出/poppler) と TLS(OpenAI・R2 への https) に必要
RUN apt-get update && apt-get install -y --no-install-recommends \
    poppler-utils ca-certificates libssl3 \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/server/target/release/server /usr/local/bin/server
ENV PORT=12000
EXPOSE 12000
CMD ["server"]
