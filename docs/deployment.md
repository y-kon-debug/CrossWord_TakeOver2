# deployment

本システムの構成は以下の通りです。  
矢印は依存関係になっていますが、どの依存がdependencyとしての依存でどの依存がWebAPIを介した依存なのかに注意してください。

```mermaid
flowchart BT
    web_crossword -->|via WebAPI| S(server)
    S -->|via WebAPI| word_analyzer
    S -->|as a dependency| text_extractor
    S -->|as a dependency| crossword_generator
    S -->|via WebAPI| R(AWS S3)
    web_crossword -->|via WebAPI| R
    text_extractor -->|via WebAPI| CV(Google Cloud Vision)
```

## 前提条件

本システムはCloudflare R2に依存しています。設定する環境変数にR2固有のものがある場合が考えられますが、素直にS3を使う時はなんかいい感じに書き換えてください。

以下Cloudflareで自分のドメインを所有している前提で話が進みますが、普通はそうではない可能性が高いため、適宜いい感じに読み替えてください。

ドメインも何もないよ〜って場合はTailscaleを利用して似たような環境を構築するといいと思います。

## 動作要件

メモリがある程度あるマシン/環境で動かすと安心です。  
4GBないしは8GB以上の環境で動かすのが良いです。

## 環境構築

### Rustのインストール

本システムのクロスワード生成機部分はRust言語で書かれています。[https://rust-lang.org](https://rust-lang.org)より、Rust言語をインストールしてください。

### Node.jsのインストール

[https://nodejs.org/ja/download](https://nodejs.org/ja/download)からインストールしてください。  
LTS付きのバージョンとnpmをnvmでインストールしておけば良いと思います。nvmの部分は人によって好みが分かれるのでnvmが嫌なら好きにしてください。

### mecab用辞書データのダウンロード

本システムではmecab互換のvibratoという形態素解析ライブラリを利用しています。mecab用の形態素解析辞書が必要なので、ダウンロードしてください。

本研究では、[現代書き言葉用UniDic](https://clrd.ninjal.ac.jp/unidic/download.html#unidic_cwj)を用いました。

## 環境変数

以下の環境変数を設定してください。

### word_analyzer

- DICT_PATH
  - 形態素解析に用いる辞書データへのパスを設定してください。
  - zst (zstd圧縮された辞書) データ、生の辞書データ両方に対応しています (はずです)

### server

- OPENAI_API_KEY
  - その名の通り、OPENAIのAPI_KEYです
  - crossword_generatorがOpenAI APIを利用するために必要です。
- GOOGLE_CLOUD_VISION_API_KEY
  - その名の通り、Cloud Vision APIを利用するためのAPI Keyです
  - Google CloudのAPI keyはkeyに利用可能なサービスが紐づいているという形なので、Cloud Vision APIにアクセスする権限を持ったkeyを用意して設定してください
  - text_extractorが画像からテキストを抽出するために必要です
- R2_ACCOUNT_ID
  - web_crosswordからファイルを受け取るために利用するもの ① です。
  - CloudflareのダッシュボードでR2のページに移動し、右下のAccount Detailsの部分から取得できます
![](./assets/r2_account_key.png)
- R2_BUCKET_NAME
  - web_crosswordからファイルを受け取るために利用するもの ② です。
  - R2で作成したバケットの名前です
  - 自分は `crossword-uploads` とか安直な名前にしてましたが、もうちょっと捻ってもいいと思います。
- R2_ACCESS_KEY_ID / R2_SECRET_ACCESS_KEY
  - web_crosswordからファイルを受け取るために利用するもの ③, ④ です。
  - R2で作成したバケットにファイルをアップロード/ファイルをダウンロードするために必要なkeyです。
  - 先ほどのAccount Detailsの部分にAPI Tokensという欄があり、Manageからページを移動すると作成できます。 (以下画像参照)
  - 作成するのはAccount API Tokensです
![](./assets/r2_access_key.png)

### webcrossword

- VITE_API_BASE_URL
  - 今までは全てシェルに設定する環境変数でしたが、この変数は <span style="color:red; font-weight: bold"> .env.development ファイルの中にあるものを編集してください </span>
  - webcrosswordからserverを参照する際にアクセスするURLです

## 実行方法

### webcrossword

```sh
npm run dev
```

本当はdevで動かすの良くないんですが、まあデバッグ用や研究用ならこれで良いでしょう。  
もしこれを外部に公開するようなことがあるならば

```sh
npm run build
npm run start
```

で起動してください。

### word_analyzer

```sh
cargo run
```

こちらも本当はcargo runで動かすの良くないんですが (以下略)

```sh
cargo build --release
./target/release/word_analyzer
```

### server

```
cargo run
```

こちらも (以下略)

```sh
cargo build --release
./target/release/server
```

---

注意点ですが、serverでクロスワードの生成を行うためにはword_analyzerがすでに起動しきった状態となっている必要があります。また、serverとword_analyzerが同じホストコンピューターで動作している前提でlocalhostを参照するようにしているので、もしそうでない状況ならば <span style="color:red; font-weight:bold;"> WORD_ANALYZER_URL という環境変数を設定してください。 </span>  
こうなる理由としては例えばCI/CDを設定した場合や、dockerコンテナで各サービスを動作させるようにしたなどが考えられますが、dockerコンテナで動かすならば、serverとword_analyzerは1つのcomposeファイルにまとめて `docker compose up -d` で動くようにした方がいいと思います。

ちなみに、引き継ぎ時点ではdockerで動かすようなことは面倒だったのでしていません。  
もしなんらかの理由でこのフレームワークを外部に公開したいという場合は、強めのマシンを用意して、docker composeやtailscaleなどを利用して公開するのが良いと思います。

## 注意したほうがいい点

### R2のCORS設定

CORS (Cross-Origin Resource Sharing)という概念があります。これをしっかり設定していないと、ブラウザに通信が弾かれたりします。  
R2にもCORSの設定が必要です。バケットの設定画面から"クロスワードパズルのWebプレイヤー"のURLをCORSのホワイトリストに登録する必要があります。

### そもそもなぜR2を使っていたのか

簡単には、通信の安定性のためです。

単にWebAPIに対してファイルを投げつけるだけならmultipartで送りつければいいだけの話です。実際、元々の実装はそうでした。git logでcommit treeを遡るとわかります。  
本研究では(わざわざ研究室の環境なりVPSなりでセットアップするのが面倒だったので)自宅サーバー上でクロスワード生成機やクロスワードプレイヤーを公開していました。

しかし、自宅のネットワークは対外向けに公開されておらず、ポート開放なども行っていません。近年はこのような環境でUDPパンチホールを行い外部にサービスを公開するのが流行っています。それを可能にする1つがCloudflare Tunnelsです。

Cloudflare Tunnelsにある程度以上のサイズのmultipartを流すとほぼ確実に破損します。それでもCloudflare Tunnelsを使いたい理由がありました。そこで、解決策としてバックエンド側でR2にファイルをアップロードできるURLを発行し、フロントエンド側からそのURLを利用してR2にファイルをアップロード。バックエンド側はR2にアップロードされたそのファイルをダウンロードすることでファイルの受け渡しを行う手法を採用しました。

仮にこのサービスを対外向けに公開することがあるならば、この点のセキュリティには気を使わなければなりません。また、ファイルの生存期間をR2側で設定しておかなければブクブクとバケットのサイズが膨れ上がり、ドル建ての請求に怯えることにもなります。