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

## 2. ローカルで起動して検証

```sh
docker compose up -d --build
```
- ブラウザで `http://localhost`（Basic認証のID/パスを入力）→ 生成を試す。
- ログ: `docker compose logs -f server`（生成時のエラーはここ）。
- 停止: `docker compose down`

## 3. さくらVPS に載せる

1. VPS に Docker / docker compose をインストール
2. このリポジトリを配置し、`.env` を作成（`SITE_ADDRESS=<VPSのFQDN>`）
3. さくらの**パケットフィルタ**と**OSのファイアウォール**で **80 / 443** を開放
4. `docker compose up -d --build`
5. `https://<FQDN>/` にアクセス（Caddy が証明書を自動取得）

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
