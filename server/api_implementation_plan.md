# serverクレート WebAPI化実装計画

## 概要
現在のserverクレート（スタンドアロンバイナリ）をAxumベースのWebAPIサーバーに変換し、複数のURL・PDFファイルを受け取ってクロスワードパズル生成機能を提供する。

## 要件
- **入力**: 複数WebURL + 複数ファイル（multipart/form-data形式）
  - 現時点では入力ファイルとしてpdfを想定しているが、将来的にはpdf以外のファイルが投げ入れられることもある
- **出力**: JSON形式のクロスワードパズル
- **画像処理**: 後回し（将来対応）
- **API設計**: 単一エンドポイント
- **パラメータ**: サーバー固定（beam_width=10, beam_depth=15）

## アーキテクチャ設計

### APIエンドポイント
```
POST /generate-crossword
Content-Type: multipart/form-data

Form fields:
- urls[]: 複数のWebURL（optional）
- files[]: 複数のファイル（optional）
```

### レスポンス形式
```json
{
  "crossword": {
    "id": "timestamp",
    "grid": [...],
    "clues": {...}
  }
}
```

## プロジェクト構造

```
server/src/
├── main.rs              # Axumサーバーセットアップ
├── handlers/
│   ├── mod.rs
│   └── crossword.rs     # メインエンドポイント
├── models/
│   ├── mod.rs
│   ├── request.rs       # multipartリクエスト構造体
│   └── response.rs      # JSONレスポンス構造体
├── services/
│   ├── mod.rs
│   ├── text_extraction.rs # 並列テキスト抽出
│   └── crossword_generation.rs # クロスワード統合
└── utils/
    ├── mod.rs
    └── validation.rs    # 入力検証
```

## 実装手順

### Phase 1: 基本WebAPIサーバー構造
1. `main.rs`をword_analyzerパターンでAxumサーバーに変更
2. 基本的なhandlers/models/services構造を作成
4. 環境変数設定（ポート3001、word_analyzer URL）

### Phase 2: multipart/form-data処理
1. `axum-multipart`依存関係追加
2. multipartリクエスト解析実装
3. ファイルサイズ制限・バリデーション追加
4. 基本的なエラーレスポンス実装

### Phase 3: 並列テキスト抽出サービス
1. `text_extraction.rs`でURL・PDF並列処理実装
2. 既存`pdf-text-extractor`ライブラリ統合
3. エラーハンドリングと部分失敗対応
4. テキスト結合とフォーマット処理

### Phase 4: word_analyzer統合
1. word_analyzerクライアント実装（HTTP POST）
2. エラーハンドリングと再試行ロジック
3. タイムアウト設定

### Phase 5: crossword_generator統合
1. 既存ライブラリとの統合
2. 固定パラメータ（width=10, depth=15）での生成
3. JSON出力フォーマット

### Phase 6: テストとリファイニング
1. エラーケースのテスト
2. 大きなファイル・多数URL対応確認
3. ログ出力追加

## 重要な実装詳細

### 依存関係追加
```toml
axum = "0.7"
axum-multipart = "0.4"
tower = "0.4"
tower-http = { version = "0.5", features = ["cors", "limit"] }
tempfile = "3.0"  # 一時ファイル処理
futures = "0.3"   # 並列処理
```

### 並列処理戦略
- **URL処理**: `futures::future::join_all`で同時並列実行
- **PDFファイル**: `tokio::task::spawn_blocking`でCPU集約処理を分離
- **エラー処理**: 個別失敗を許容、成功した分だけでクロスワード生成

### エラーハンドリング
- 入力バリデーション → 400 Bad Request
- 部分失敗 → 成功分で処理継続
- word_analyzer通信失敗 → 503 Service Unavailable
- クロスワード生成失敗 → 500 Internal Server Error

### 設定値
```rust
const MAX_FILE_SIZE: usize = 4 * 1024 * 1024 * 1024; // 4GB
const MAX_FILES: usize = 20;
const MAX_URLS: usize = 20;
const BEAM_WIDTH: usize = 10;
const BEAM_DEPTH: usize = 15;
const WORD_ANALYZER_URL: &str = "http://localhost:3000";
const SERVER_PORT: u16 = 12000;
```

## 主要な修正・作成ファイル

### 新規作成ファイル
- `/home/yourein/Codes/k-yamazaki/server/src/handlers/mod.rs`
- `/home/yourein/Codes/k-yamazaki/server/src/handlers/crossword.rs`
- `/home/yourein/Codes/k-yamazaki/server/src/models/request.rs`
- `/home/yourein/Codes/k-yamazaki/server/src/models/response.rs`
- `/home/yourein/Codes/k-yamazaki/server/src/services/text_extraction.rs`
- `/home/yourein/Codes/k-yamazaki/server/src/services/crossword_generation.rs`
- `/home/yourein/Codes/k-yamazaki/server/src/error.rs`

### 大幅修正ファイル
- `/home/yourein/Codes/k-yamazaki/server/src/main.rs` - Axumサーバー化
- `/home/yourein/Codes/k-yamazaki/server/Cargo.toml` - 依存関係追加

### 参考・再利用ファイル
- `/home/yourein/Codes/k-yamazaki/word_analyzer/src/main.rs` - Axumサーバー設定パターン
- `/home/yourein/Codes/k-yamazaki/word_analyzer/src/handlers/tokenize.rs` - ハンドラーパターン
- `/home/yourein/Codes/k-yamazaki/server/src/model/analyzer.rs` - 既存のTextRequest/Tokens構造体

## 既存ロジックの再利用

### 完全再利用
- `pdf_text_extractor` ライブラリ全体
- `crossword_generator` ライブラリ全体
- `model/analyzer.rs`のデータ構造体と変換ロジック
- 現在のmain.rsのデータフローパターン（WebAPI化して再実装）

### 部分修正
- エラーハンドリング: `panic!`/`expect()` → `anyhow::Result<T>`
- 入力処理: ハードコード → multipart解析
- 出力処理: `println!` → JSON HTTP レスポンス

## テスト計画

### 手動テスト
1. 単一URL → 成功
2. 単一PDFファイル → 成功
3. 複数URL + 複数PDF → 成功
4. 無効URL混在 → 部分成功
5. 大きなファイル → エラーハンドリング
6. word_analyzerサーバー停止 → エラーレスポンス

### 期待される結果
- multipart/form-dataでの複数ソース受信
- 並列処理による高速化
- 部分失敗時の適切なエラー情報

## 完成後の使用方法

```bash
# サーバー起動（ポート12000）
cd server && cargo run

# リクエスト例
curl -X POST http://localhost:12000/generate-crossword \
  -F "urls[]=https://example1.com" \
  -F "urls[]=https://example2.com" \
  -F "files[]=@document1.pdf" \
  -F "files[]=@document2.pdf"
```

この計画により、現在のserverクレートを複数入力対応のWebAPIサーバーに変換し、word_analyzerとの連携を維持しながらクロスワードパズル生成機能を提供できるようになります。