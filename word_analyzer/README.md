# Word Analyzer WebAPI

日本語テキストから名詞を抽出するWebAPIサーバーです。

## 起動方法

```bash
# 辞書ファイルのパスを設定
export DICT_PATH="/path/to/dictionary.dic"

# サーバー起動
cargo run
```

## API

### POST /tokenize

**リクエスト**
```json
{
  "text": "今日は良い天気です。"
}
```

**レスポンス**
```json
{
  "tokens": [
    {"word": "今日", "katakana": "キョウ"},
    {"word": "天気", "katakana": "テンキ"}
  ]
}
```

## 使用例

```bash
curl -X POST http://localhost:3000/tokenize \
  -H "Content-Type: application/json" \
  -d '{"text": "今日は良い天気です。"}'
```

## 設定

- `DICT_PATH`: 辞書ファイルのパス
- `PORT`: ポート番号（デフォルト: 3000）