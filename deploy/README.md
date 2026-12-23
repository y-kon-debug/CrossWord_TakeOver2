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

## 5. 手元のPCから固定URLで公開（Tailscale Funnel・Docker不要）

PCで動かしている間だけ、`https://<PC名>.<tailnet名>.ts.net` という**固定URL**で公開する方法。
無料・独自ドメイン不要・ポート開放不要。利用者側に Tailscale は不要。

### 初回だけ
1. Tailscale をインストール（管理者権限の確認が出る）:
   ```
   winget install Tailscale.Tailscale
   ```
2. タスクトレイの Tailscale からログインし、このPCを tailnet に参加させる。
3. 管理画面（https://login.tailscale.com/admin/dns）で **MagicDNS** と **HTTPS Certificates** を有効にする。
4. 初回に `tailscale funnel` を実行すると、Funnel を許可するためのURLが表示されるので、開いて許可する。

### 毎回の起動
1. バックエンド（`word_analyzer` → `server`）を起動
2. フロントをビルド（`webcrossword` で `npm run build`。`.env.production` が `/api` を指定済み）
3. リポジトリのルートで Caddy を起動（`deploy/Caddyfile.local`、`:8787` で待受、Basic認証）
4. 別のターミナルで Funnel を起動（このターミナルを開いている間だけ公開される）:
   ```
   tailscale funnel 8787
   ```
   表示される `https://<PC名>.<tailnet名>.ts.net` が固定の公開URL。
5. 終了は各ターミナルで Ctrl+C。

※ `tailscale funnel --bg 8787` にすると常駐し、PCを再起動しても公開が続く。
  止めるときは `tailscale funnel reset`。「起動中だけ公開」にしたいなら `--bg` は付けない。

### 評価実験の記録と出題方式
サーバの `LOG_DIR`（未設定なら server を起動したフォルダの `logs`）に次のファイルができる／置く。

| ファイル | 内容 |
|---|---|
| `participants.csv` | 参加者IDと、そのIDを使っている端末（自動。1行に1台。行を消すとその端末の登録を取り消せる） |
| `crossword.db` | **参加者の進捗の本体**（自動）：単元・語・解答・パズル・解きかけの盤面。同じIDなら別の端末でも続きができる |
| `passcodes.csv` | **実験担当者が作る**：参加者IDごとの合言葉（新しい端末で使い始めるときの本人確認） |
| `attempts.csv` | 1語ごとの解答の記録（自動） |
| `puzzles.csv` | 1回の生成ごとの記録：難易度・おすすめ難易度・出題方式・候補の語と盤面の語（それぞれ出題時点の到達度つき）（自動） |
| `conditions.csv` | **実験担当者が書く**：参加者ごとの出題方式 |

`conditions.csv` の書き方（Excel でも可。UTF-8 で保存）:
```
参加者ID,出題方式
P01,適応
P02,固定
```
- 適応: 学習者の語ごとの到達度に合わせて出題（盤面の約半分＝4語を、解いたが身についていない語＝境界・未知の復習にし、残りは新しい語と既知1語まで）し、単元ごとのおすすめ難易度を表示する。
- 固定: 到達度を使わずに出題し、おすすめ難易度も出さない。
- 書いていない参加者は「適応」。サーバの起動し直しは不要（生成のたびに読み直す。画面のおすすめ表示は参加者がページを開き直したときに反映）。

### 合言葉（本人確認）
参加者が新しい端末で使い始めるとき（ブラウザのデータを消した後も含む）は、IDと合言葉を入力する。
合言葉は `server` フォルダで次のように作る（すでにあるIDはそのまま。サーバの起動し直しは不要）。

```powershell
cargo run --release --bin passcodes -- P01..P20
```

- 作った合言葉（数字6桁）が一覧で表示され、`logs/passcodes.csv` に保存される。IDカードに一緒に印刷して配る。
- 合言葉があるIDは、1台目の端末でも合言葉が要る（他人に先にIDを使われないように）。登録済みの端末では二度と聞かれない。
- 合言葉の無いIDは、これまでどおり最初の1台だけで使える。
- 同じIDで合言葉を10回続けて間違えると、1時間そのIDの合言葉を受け付けない（サーバを起動し直すと解除）。
- 合言葉を作り直すときは、`passcodes.csv` のその行を消してからもう一度実行する。

### 進捗のバックアップ
`logs/crossword.db`（と同じフォルダの `crossword.db-wal`・`crossword.db-shm`）が全参加者の進捗。
サーバを止めてから `logs` フォルダごとコピーすればよい。
参加者がサーバ管理になる前から端末に持っていた記録は、その参加者が次にIDを入力したときに自動でサーバへ送られる。

### ファイル（PDF）からの生成を使う場合
URLが固定されるので、R2 バケットの CORS に公開URLを一度登録すればよい
（Cloudflare ダッシュボード → R2 → バケット → Settings → CORS Policy）:
```json
[
  {
    "AllowedOrigins": ["https://<PC名>.<tailnet名>.ts.net"],
    "AllowedMethods": ["PUT", "GET"],
    "AllowedHeaders": ["*"],
    "MaxAgeSeconds": 3600
  }
]
```

## 撤去（やめるとき）

この構成は次を消すだけで撤去できます（アプリ本体には影響しません）:
`docker-compose.yml` / `.env` / `.env.example` / `.dockerignore` /
`deploy/` / `server/Dockerfile` / `word_analyzer/Dockerfile` /
`word_analyzer/.dockerignore` / `english_pos_service/Dockerfile` /
`english_pos_service/.dockerignore`、および `.gitignore` の `.env` 行。
