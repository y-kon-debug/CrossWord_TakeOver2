# syntax=docker/dockerfile:1
# フロント(webcrossword)をビルドし、Caddy に同梱して配信するイメージ。
# ★ビルドコンテキストはリポジトリルート（compose 側で context: . / dockerfile: deploy/caddy.Dockerfile）。

# 1) フロントをビルド
FROM node:20-bookworm AS web
WORKDIR /web
COPY webcrossword/package*.json ./
RUN npm ci
COPY webcrossword/ ./
# バックエンドは同一オリジンの /api 経由（Caddy がリバースプロキシ）。
# これにより CORS 不要・URL ハードコード不要になる。
ENV VITE_API_BASE_URL=/api
RUN npm run build

# 2) Caddy に成果物と設定を載せる
FROM caddy:2
COPY deploy/Caddyfile /etc/caddy/Caddyfile
COPY --from=web /web/dist /srv
