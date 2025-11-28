# リクエスト用Scheme

```rust
struct Text {
    text: String
}
```

# レスポンス/内部用Schema

```rust
#[derive(Debug, Copy)]
struct Token {
    word: String,
    katakana: String
}
```

```rust
#[derive(Debug, Copy)]
struct Tokens {
    tokens: Vec<Token>
}
```

# API schema

## tokenize

```
POST /tokenize
```

body: struct Text as JSON
response: struct Tokens as JSON