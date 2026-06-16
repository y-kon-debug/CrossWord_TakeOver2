# セットアップ手順書（はじめての人向け）

このドキュメントは、**このシステムを初めて触る人**が、ゼロから起動できるようになることを目的としています。
コマンドはそのままコピペできるように書いてあります。順番どおりに進めてください。

> 補足：より詳しい背景や設計思想は [`deployment.md`](./deployment.md) を参照してください。本書はそれを「初心者向けに手順化」したものです。

---

## 0. このシステムは何でできているか（全体像）

このシステムは **5つの部品** が連携して動きます。クロスワードを生成するには、このうち下の4つを**それぞれ別プロセスとして起動**しておく必要があります。

| 部品 | 言語 | ポート | 役割 | 起動が必要か |
|---|---|---|---|---|
| **english_pos_service** | Python | 8001 | 英語の品詞解析 | 必要（※英語を使う場合は必須） |
| **word_analyzer** | Rust | 3000 | 日本語の形態素解析 | 必要 |
| **server** | Rust | 12000 | 全体の司令塔（API） | 必要 |
| **webcrossword** | TypeScript/React | 5173 | 画面（ブラウザUI） | 必要 |
| crossword_generator / pdf-text-extractor / common_models | Rust | — | serverに組み込まれるライブラリ | 不要（serverと一緒にビルドされる） |

**通信は全てHTTP + JSON**です。データベースはありません（一時ファイルはCloudflare R2に置きます）。

起動順序のイメージ：
```
① english_pos_service（英語解析）
② word_analyzer（日本語解析）   ← ①が起動してから
③ server（司令塔）             ← ②が「起動しきって」から
④ webcrossword（画面）         ← ③が起動してから
```

---

## 1. 事前に用意するもの（アカウント・APIキー）

このシステムは外部サービスを使うため、**先に3つのАPIキー等を取得**しておきます。これが無いと一部機能が動きません。

| 必要なもの | 用途 | 無いとどうなる |
|---|---|---|
| **OpenAI APIキー** | ヒント文の生成 | クロスワードのヒントが作れない |
| **Google Cloud Vision APIキー** | 画像からの文字抽出(OCR) | 画像ファイルからの生成ができない |
| **Cloudflare R2**（アカウントID・バケット名・アクセスキー2種） | アップロードファイルの一時保管 | ファイルアップロードでの生成ができない |

> R2の取得方法は [`deployment.md` の「環境変数」節](./deployment.md) に画像付きで説明があります。
> URL（Webページ）だけで生成する分には、OpenAIキーがあれば最低限動きます。画像やPDFアップロードを使うときにVisionとR2が必要です。

---

## 2. 必要なソフトをインストールする

以下の4つをマシンにインストールします。**すでに入っているものは飛ばしてOK**です。

### 2-1. Git
- https://git-scm.com/ からインストール。
- 確認: ターミナルで `git --version` がバージョンを表示すればOK。

### 2-2. Rust（server と word_analyzer のビルドに必要）
- https://rust-lang.org の指示に従ってインストール（`rustup` 経由）。
- 確認: `cargo --version` がバージョンを表示すればOK。

### 2-3. Node.js（画面のビルドに必要）
- https://nodejs.org/ja/download から **LTS版** をインストール。
- 確認: `node --version` と `npm --version` が表示されればOK。

### 2-4. Python（英語解析サービスに必要）
- **Python 3.13** を推奨します。
  - ⚠️ 注意：`english_pos_service/requirements.txt` には `spacy==3.7.2` と書いてありますが、**この古いバージョンは新しいPythonではインストールに失敗します**。後述の手順では**最新のspaCyを使う**ので、requirements.txt のバージョン指定はそのまま使いません。
- 確認: `python --version`（Windowsでは `py -3.13 --version`）が表示されればOK。

---

## 3. ソースコードを取得する

```bash
git clone https://github.com/y-kon-debug/CrossWord_TakeOver2.git
cd CrossWord_TakeOver2
```

> すでにクローン済みならこの手順は不要です。以降、コマンドは**このフォルダ（リポジトリのルート）を起点**に説明します。

---

## 4. 日本語辞書をダウンロードする（word_analyzer用）

日本語の形態素解析に辞書データが必要です。

1. [現代書き言葉用UniDic](https://clrd.ninjal.ac.jp/unidic/download.html#unidic_cwj) をダウンロード。
2. 解凍して、どこか分かりやすい場所に置く（例：`C:\dictionaries\unidic-cwj`）。
3. **そのフォルダのパスを控えておく**（後で `DICT_PATH` に設定します）。

> zstd圧縮された辞書・生の辞書のどちらでも動作します。

---

## 5. 各部品をセットアップする

### 5-1. english_pos_service（Python）

```bash
cd english_pos_service

# 必要なライブラリをインストール（最新のspaCyを使う）
py -3.13 -m pip install --only-binary=:all: spacy
py -3.13 -m pip install fastapi uvicorn

# 英語モデルをダウンロード
py -3.13 -m spacy download en_core_web_sm

cd ..
```

> macOS/Linuxでは `py -3.13` の代わりに `python3` を使ってください。

### 5-2. word_analyzer（Rust）

ビルドのみ先に通しておくと安心です（初回は時間がかかります）。

```bash
cd word_analyzer
cargo build --release
cd ..
```

### 5-3. server（Rust）

```bash
cd server
cargo build --release
cd ..
```

### 5-4. webcrossword（フロントエンド）

```bash
cd webcrossword
npm install
cd ..
```

---

## 6. 環境変数を設定する

各サービスは環境変数で設定を読み込みます。**ターミナルを分けて起動するので、それぞれのターミナルで設定**します。

### 6-1. word_analyzer 用

| 変数 | 設定する値 |
|---|---|
| `DICT_PATH` | 手順4で控えた辞書フォルダのパス |

### 6-2. server 用

| 変数 | 説明 |
|---|---|
| `OPENAI_API_KEY` | OpenAIのAPIキー |
| `GOOGLE_CLOUD_VISION_API_KEY` | Google Cloud VisionのAPIキー（画像を使う場合） |
| `R2_ACCOUNT_ID` | CloudflareのアカウントID |
| `R2_BUCKET_NAME` | R2バケット名 |
| `R2_ACCESS_KEY_ID` | R2のアクセスキーID |
| `R2_SECRET_ACCESS_KEY` | R2のシークレットアクセスキー |

> serverとword_analyzerを**別マシン**で動かす場合のみ、serverに `WORD_ANALYZER_URL`（例：`http://192.168.1.10:3000`）を追加設定してください。同じマシンなら不要です（自動でlocalhostを見ます）。

### 6-3. webcrossword 用（ファイルを編集）

これだけは環境変数ではなく**ファイルを編集**します。
`webcrossword/.env.development` を開き、serverのURLを設定：

```
VITE_API_BASE_URL=http://localhost:12000
```

（同じマシンで動かすならこのままでOK）

---

## 7. 起動する（4つのターミナルを使う）

**ターミナルを4つ開き**、それぞれで1サービスずつ起動します。順番が重要です。

### ターミナル①：english_pos_service（最初に起動）

```bash
cd english_pos_service
py -3.13 main.py
```

✅ `Application startup complete.` と表示され、`http://localhost:8001` で待機すれば成功。

### ターミナル②：word_analyzer

環境変数をセットしてから起動します。

**Windows (PowerShell):**
```powershell
$env:DICT_PATH = "C:\dictionaries\unidic-cwj"
cd word_analyzer
cargo run --release
```

**macOS/Linux (bash):**
```bash
export DICT_PATH=/path/to/unidic-cwj
cd word_analyzer
cargo run --release
```

✅ 起動しきるまで待つ（次のserverはこれが完了してから起動）。

### ターミナル③：server

環境変数を全部セットしてから起動します。

**Windows (PowerShell):**
```powershell
$env:OPENAI_API_KEY = "sk-..."
$env:GOOGLE_CLOUD_VISION_API_KEY = "..."
$env:R2_ACCOUNT_ID = "..."
$env:R2_BUCKET_NAME = "crossword-uploads"
$env:R2_ACCESS_KEY_ID = "..."
$env:R2_SECRET_ACCESS_KEY = "..."
cd server
cargo run --release
```

**macOS/Linux (bash):**
```bash
export OPENAI_API_KEY=sk-...
export GOOGLE_CLOUD_VISION_API_KEY=...
export R2_ACCOUNT_ID=...
export R2_BUCKET_NAME=crossword-uploads
export R2_ACCESS_KEY_ID=...
export R2_SECRET_ACCESS_KEY=...
cd server
cargo run --release
```

✅ `Starting server on 0.0.0.0:12000` と表示されれば成功。

### ターミナル④：webcrossword（画面）

```bash
cd webcrossword
npm run dev
```

✅ 表示されたURL（通常 `http://localhost:5173`）をブラウザで開く。

---

## 8. 動作確認

1. ブラウザで `http://localhost:5173` を開く。
2. URLを入力するか、ファイルをアップロードし、言語・難易度を選んで生成。
3. 生成が進み、クロスワードが表示されれば**セットアップ成功**です。

各サービスが生きているかは、以下でも確認できます：
```bash
curl http://localhost:8001/health     # english_pos_service
curl http://localhost:12000/r2/health # server（R2接続確認）
```

---

## 9. よくあるトラブル

| 症状 | 原因と対処 |
|---|---|
| `address already in use` / ポートが使用中 | 同じサービスが既に起動している。`netstat -ano \| findstr :8001`（Win）で確認し、不要なら停止 |
| 英語生成でエラー | english_pos_service（:8001）が起動していない。ターミナル①を確認 |
| 生成が始まらない／タイムアウト | word_analyzer(:3000)が「起動しきる前」にserverを起動した可能性。word_analyzerの起動完了を待ってからserverを起動 |
| ヒントが作れない | `OPENAI_API_KEY` が未設定／無効 |
| 画像アップロードが失敗 | `GOOGLE_CLOUD_VISION_API_KEY` またはR2系の環境変数が未設定 |
| ブラウザで通信が弾かれる(CORS) | R2バケットのCORS設定にフロントのURLを登録する（[deployment.md](./deployment.md)参照） |
| spaCyのインストールが失敗 | 古い`spacy==3.7.2`を入れようとしている。手順5-1のとおり**最新版**を入れる |

---

## 10. 常時起動（24時間運用）にする場合

上記は手動起動の手順です。研究室で**落ちても自動復旧する常時起動**にするには：

- **`cargo run` ではなく `cargo build --release` で作ったバイナリ**（`target/release/server` 等）を直接実行する（高速・安定）。
- 4プロセスを**プロセス管理ツール**で監視・自動再起動する：
  - Windows: タスクスケジューラ、または [NSSM](https://nssm.cc/)（サービス化ツール）
  - Linux: **systemd** のユニットファイル、または **Docker Compose**
- フロントは `npm run build` した `webcrossword/dist/` を **nginx / Caddy** などの静的配信サーバーで公開する（`npm run dev` は開発用なので常時運用には不向き）。
- R2バケットに**ライフサイクル削除ポリシー**を設定し、一時ファイルが溜まり続けないようにする。

具体的なサービス登録ファイル（systemd unit / 起動バッチ等）が必要なら、運用するOSに合わせて別途用意できます。
