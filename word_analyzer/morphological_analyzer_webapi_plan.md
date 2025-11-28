# 構文解析器 WebAPI実装計画

## 概要

既存の構文解析器実装 (`../pdf-text-extractor/src/morphological_analyzer.rs`) をベースに、WebAPIとして利用可能な構文解析サービスを実装する。

## 現状分析

### 既存実装の特徴

- **ライブラリ**: `vibrato` (形態素解析エンジン)
- **主要機能**: `extract_nouns()` - 名詞の抽出と頻度カウント
- **構造体**: `WordFeature` - 詳細な形態素情報を保持
- **フィルタリング**: 意味のない名詞を除外する仕組み

### 要求仕様（schema.md）

- **エンドポイント**: `POST /tokenize`
- **入力**: `{ "text": string }`
- **出力**: `{ "tokens": [{ "word": string, "katakana": string }] }`
- **抽出対象**: 名詞のみ（既存実装と同様）

## 実装計画

### 1. プロジェクト構造

```
word_analyzer/
├── Cargo.toml
├── src/
│   ├── main.rs          # メインエントリーポイント
│   ├── lib.rs           # ライブラリルート
│   ├── models/
│   │   ├── mod.rs
│   │   ├── request.rs   # リクエスト用スキーマ
│   │   └── response.rs  # レスポンス用スキーマ
│   ├── handlers/
│   │   ├── mod.rs
│   │   └── tokenize.rs  # /tokenize エンドポイントハンドラー
│   ├── services/
│   │   ├── mod.rs
│   │   └── analyzer.rs  # 形態素解析ロジック
│   └── utils/
│       ├── mod.rs
│       └── dict_loader.rs # 辞書ロード処理
├── dictionaries/        # 辞書ファイル格納
└── README.md
```

### 2. 実装フェーズ

#### フェーズ1: 基盤セットアップ
- [ ] Cargoプロジェクトの初期化
- [ ] 依存関係の設定
  - `vibrato` (形態素解析)
  - `axum` or `actix-web` (WebAPIフレームワーク)
  - `serde` (JSONシリアライゼーション)
  - `tokio` (非同期ランタイム)
  - `anyhow` (エラーハンドリング)

#### フェーズ2: データモデル実装
- [ ] リクエスト用スキーマ実装
  ```rust
  #[derive(Deserialize)]
  struct TextRequest {
      text: String,
  }
  ```
- [ ] レスポンス用スキーマ実装
  ```rust
  #[derive(Serialize)]
  struct Token {
      word: String,
      katakana: String,
  }

  #[derive(Serialize)]
  struct TokenResponse {
      tokens: Vec<Token>,
  }
  ```

#### フェーズ3: 解析サービス実装
- [ ] 既存の `WordFeature` を流用した解析エンジン
- [ ] 名詞抽出機能の実装
  - 既存の `extract_nouns()` ロジックをベース
  - 名詞のみを対象（`feature.pos1 == "名詞"`）
  - カタカナ読み取得ロジック
  - 既存のフィルタリング機能（`is_meaningful_noun`）
- [ ] 辞書ロード機能

#### フェーズ4: WebAPIハンドラー実装
- [ ] `/tokenize` エンドポイント実装
- [ ] エラーハンドリング
- [ ] リクエストバリデーション

#### フェーズ5: サーバー設定
- [ ] サーバー起動処理
- [ ] ルーティング設定
- [ ] ミドルウェア設定（CORS、ログなど）

### 3. 技術的課題と対応

#### 課題1: カタカナ読み取得
**問題**: 既存実装では読み情報の優先順位が複雑
**解決策**: 既存の優先順位ロジックを活用
```rust
fn extract_katakana_reading(feature: &WordFeature, surface: &str) -> String {
    // 既存実装と同じ優先順位: l_form > kana_token > 表層形
    if let Some(l_form) = &feature.l_form {
        l_form.clone()
    } else if let Some(kana_token) = &feature.kana_token {
        kana_token.clone()
    } else {
        surface.to_string()
    }
}
```

#### 課題2: 辞書ファイルの管理
**問題**: vibrato辞書のロードとメモリ管理
**解決策**:
- アプリケーション起動時に辞書を一度ロード
- `Arc<Dictionary>` でスレッド間共有
- 環境変数で辞書パスを指定可能

#### 課題3: パフォーマンス
**問題**: 大きなテキストの処理時間
**解決策**:
- 非同期処理の活用
- テキスト長制限の実装
- 必要に応じて並列処理

### 4. 実装詳細

#### 4.1 解析サービス（analyzer.rs）
```rust
pub struct MorphologicalWebAnalyzer {
    tokenizer: Arc<Tokenizer>,
}

impl MorphologicalWebAnalyzer {
    pub fn new(dict: Dictionary) -> Self {
        Self {
            tokenizer: Arc::new(Tokenizer::new(dict)),
        }
    }

    pub async fn extract_noun_tokens(&self, text: &str) -> Result<Vec<Token>> {
        // 既存の extract_nouns() ロジックをベースに、名詞のみを抽出
        // 頻度カウントは除去し、Token形式で返却
    }
}
```

#### 4.2 ハンドラー（tokenize.rs）
```rust
pub async fn tokenize_handler(
    State(analyzer): State<Arc<MorphologicalWebAnalyzer>>,
    Json(req): Json<TextRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    let tokens = analyzer.extract_noun_tokens(&req.text).await?;
    Ok(Json(TokenResponse { tokens }))
}
```

### 5. テスト計画

#### 5.1 ユニットテスト
- [ ] 解析機能のテスト
- [ ] カタカナ読み取得のテスト
- [ ] エラーケースのテスト

#### 5.2 統合テスト
- [ ] APIエンドポイントのテスト
- [ ] 大きなテキストの処理テスト
- [ ] 同時リクエスト処理テスト

#### 5.3 パフォーマンステスト
- [ ] レスポンス時間測定
- [ ] メモリ使用量測定

### 6. 配信・運用計画

#### 6.1 Docker化
- [ ] Dockerfileの作成
- [ ] 辞書ファイルを含むイメージ構築

#### 6.2 設定管理
- [ ] 環境変数による設定
- [ ] ログレベル設定
- [ ] ポート設定

#### 6.3 監視・ログ
- [ ] 構造化ログ実装
- [ ] メトリクス収集
- [ ] ヘルスチェックエンドポイント

### 7. 既存実装との関係

- **独立性**: 既存の `pdf-text-extractor` には影響を与えない
- **コード再利用**: `WordFeature` 構造体とパース処理を流用
- **辞書共有**: 同じUniDic辞書を使用（別コピー）

### 8. 想定される拡張

#### 将来的な機能追加
- [ ] 形態素の詳細情報取得API
- [ ] 頻度カウント機能付きAPI（既存の `extract_nouns()` 完全互換）
- [ ] 複数テキストのバッチ処理
- [ ] WebSocket による長時間処理
- [ ] 全品詞対象のトークナイゼーションAPI

#### パフォーマンス改善
- [ ] 結果キャッシュ
- [ ] 辞書の最適化
- [ ] 並列処理の導入

### 9. 実装上のポイント

#### 既存コードの流用
- **名詞判定**: `feature.pos1 == Some("名詞".to_string())` の条件を維持 (`../pdf-text-extractor/src/morphological_analyzer.rs:112`)
- **フィルタリング**: `is_meaningful_noun()` 関数をそのまま活用 (`../pdf-text-extractor/src/morphological_analyzer.rs:141-171`)
- **読み取得ロジック**: 既存の優先順位 (`l_form` → `kana_token` → 表層形) を維持 (`../pdf-text-extractor/src/morphological_analyzer.rs:115-121`)

#### 出力形式の差異
- **既存**: `"表層形 読み 頻度"` の文字列配列
- **新API**: `[{"word": "表層形", "katakana": "読み"}]` のJSON配列
- **重複処理**: 既存は頻度カウントでまとめるが、新APIでは各出現を個別にToken化

## まとめ

この計画に沿って実装することで、既存の名詞抽出機能を効果的にWebAPI化できます。特に既存実装の `extract_nouns()` ロジック、`WordFeature` 構造体、`is_meaningful_noun()` フィルタリング機能を最大限活用し、安定した名詞抽出APIサービスを提供できる見込みです。

頻度カウント機能を除去してToken形式で出力することで、schema.mdの要求仕様に準拠しつつ、既存の品質の高いフィルタリングロジックを維持できます。