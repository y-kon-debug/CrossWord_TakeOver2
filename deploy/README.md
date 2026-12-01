# デプロイ（docker compose で一式公開）

限定公開（Basic認証）＋ docker compose ＋ Caddy（自動HTTPS）で、
フロント・バックエンド群をまとめて起動するための構成です。
コンテナ化してあるので、手元でもさくらVPSでも同じ手順で動きます。

## 構成

```
[利用者] ──HTTPS──> caddy ──/──→ フロント(SPA, 同梱)
                      └─/api/*→ server:12000 ──→ word_analyzer:3000 ──→ english_pos:8001
                                             ├─→ OpenAI / Cloud Vision / R2
```

- Dockerfile: `server/Dockerfile`, `word_analyzer/Dockerfile`,
  `english_pos_service/Dockerfile`, `deploy/caddy.Dockerfile`
- まとめ: ルートの `docker-compose.yml`、設定 `deploy/Caddyfile`、秘密情報 `.env`

> ⚠️ これらのファイルはコードから起こした初版です。この開発環境には Docker が無く
> **ビルド/起動の検証はまだ行えていません。** 実際に `docker compose up` した際の
> ビルドエラー（不足する path 依存クレート、辞書パス、TLS ライブラリ等）は
> 一緒に潰していく前提です。

## 1. 準備（秘密情報）

```sh
cp .env.example .env
```
`.env` を編集:
- `OPENAI_API_KEY`（必須）、必要なら `GOOGLE_CLOUD_VISION_API_KEY`
- `R2_ACCOUNT_ID` / `R2_BUCKET_NAME` / `R2_ACCESS_KEY_ID` / `R2_SECRET_ACCESS_KEY`
- `SITE_ADDRESS`（ローカルは `:80`、本番は VPS の FQDN）
- `BASIC_USER` と `BASIC_HASH`（合言葉）。ハッシュ生成:
  ```sh
  docker run --rm caddy caddy hash-password --plaintext 'あなたのパスワード'
  ```

## 2. 公開方法を選ぶ（3通り）

ベースの `docker-compose.yml` は**ホストのポートを一切公開しません**。
公開方法を用途別オーバーライドで選びます（共有VPSでもポートを奪いません）。

### A. クイックトンネル（★ポート開放不要・アカウント不要・最速）
```sh
docker compose -f docker-compose.yml -f docker-compose.quicktunnel.yml up -d --build
# 公開URL（使い捨て）をログで確認:
docker compose -f docker-compose.yml -f docker-compose.quicktunnel.yml logs -f cloudflared
#  → https://xxxx.trycloudflare.com が表示される
```
イベント/検証に最適。URLは起動のたびに変わる。

### B. 名前付きトンネル（★ポート開放不要・安定URL/独自ドメイン）
1. Cloudflare Zero Trust → Networks → Tunnels → Create tunnel（Cloudflared型）
2. 発行トークンを `.env` の `CLOUDFLARE_TUNNEL_TOKEN` に設定
3. Public hostname を追加し Service を `HTTP` / `caddy:80` に設定
```sh
docker compose -f docker-compose.yml -f docker-compose.tunnel.yml up -d --build
```

### C. ポート開放（自前HTTPS。80/443を受信許可できる場合のみ）
`.env` の `SITE_ADDRESS` を公開FQDNにしてから:
```sh
docker compose -f docker-compose.yml -f docker-compose.ports.yml up -d --build
```

### 共通
- アクセスは Basic 認証（`BASIC_USER` / パスワード）。
- ログ: `docker compose -f docker-compose.yml -f <選んだファイル> logs -f server`
- 停止: `docker compose -f docker-compose.yml -f <選んだファイル> down`
- ローカル検証だけなら A が手軽（トンネルURLでも localhost でもなく、まず動作確認したいなら C を SITE_ADDRESS=:80 で使い `http://localhost` でも可）。

## 3. VPS（さくらVPS等）に載せる

1. VPS に Docker / docker compose をインストール
2. `git clone -b redesign <repo>` し、`.env` を作成
3. 公開方法を選ぶ:
   - **ポート開放できない／共有機で他者に影響させたくない → トンネル（推奨）**
     - クイック: `docker compose -f docker-compose.yml -f docker-compose.quicktunnel.yml up -d --build`
     - 安定URL: `.env` に `CLOUDFLARE_TUNNEL_TOKEN` を入れて
       `docker compose -f docker-compose.yml -f docker-compose.tunnel.yml up -d --build`
     - ※トンネルは**受信ポート開放が不要**。さくらのパケットフィルタ設定も不要。
   - **自前HTTPSにしたい（80/443を開放できる）場合のみ** → パケットフィルタ＋OSで 80/443 を開放し、
     `SITE_ADDRESS=<FQDN>` にして
     `docker compose -f docker-compose.yml -f docker-compose.ports.yml up -d --build`

## 4. 公開前チェック

- OpenAI / GCP の**課金ハードリミット・予算アラート**を設定（Basic認証内でも保険）
- R2 バケットの CORS を公開オリジンに限定、アップロードの自動削除（ライフサイクル）
- メモリ 4GB 以上（できれば 8GB）

## 撤去（やめるとき）

この構成は次を消すだけで撤去できます（アプリ本体には影響しません）:
`docker-compose.yml` / `.env` / `.env.example` / `.dockerignore` /
`deploy/` / `server/Dockerfile` / `word_analyzer/Dockerfile` /
`word_analyzer/.dockerignore` / `english_pos_service/Dockerfile` /
`english_pos_service/.dockerignore`、および `.gitignore` の `.env` 行。
