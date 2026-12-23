# 学習者と進捗のサーバ管理 設計

> 状態: 9章の1〜5を実装済み（2026-12-23）。6（担当者用の一覧画面）は未実装。
> 関連: `webcrossword/docs/learning-dashboard-design.md` の「5. アーキテクチャと永続化」のフェーズ2にあたる。

## 0. 実装の要点（設計からの変更を含む）

- 保存先は SQLite（`LOG_DIR/crossword.db`、Rust の `rusqlite`）。表は `attempts`・`learning_meta`（単元と語の一覧）・`puzzles`・`progress`（`server/src/services/progress_db.rs`）。
  中身は画面のデータの形（JSON）のまま保存し、サーバは到達度の計算に要る項目だけを読む（画面の形を変えてもサーバの表を変えなくて済むように）。
- 端末の登録（`participants.csv`）・出題方式（`conditions.csv`）・合言葉（`passcodes.csv`）は、担当者が手で見たり直したりできるよう CSV のままにした。`participants.csv` は1行に1台で、同じIDの行が複数あってよい。
- 本人確認は合言葉（5章のA）。合言葉のあるIDは、未登録の端末なら1台目でも合言葉が要る。合言葉の無いIDは従来どおり最初の1台だけ。10回続けて間違えると1時間締め出す。作るコマンド: `cargo run --release --bin passcodes -- P01..P20`。
- 進捗の API（`server/src/handlers/progress.rs`）は、ヘッダ `X-Device-Token` がそのIDの登録済みの端末のときだけ受け付ける。
  `GET /participants/{id}/state`・`POST .../attempts`・`PUT .../learning`・`PUT .../puzzles/{puzzleId}`・`PUT .../progress/{puzzleId}`（新しい保存だけ反映）。
- 画面は、ID入力時に端末とサーバの保存分を合わせ（`services/progressSync.ts` の `syncParticipant`。解答はIDで重複を除いた和、単元は和、盤面は新しいほう）、その後の変化を送り続ける（学習データは `createSyncedRepository`、パズルと盤面は `startProgressWatcher`）。localStorage はそのままキャッシュとして使う。
  サーバ管理にする前の端末の記録も、この同期で自動的にサーバへ送られる（8章の1・3）。8章の2（`attempts.csv` の取り込み）は、端末の記録とIDが合わず二重になるおそれがあるので行っていない。
- 到達度の計算は Rust に移した（`server/src/services/mastery.rs`）。画面と共通のテスト用データ `webcrossword/src/utils/mastery.fixture.json` で、両方が同じ結果になることを確かめている。
  適応出題では、サーバに保存した解答から計算した到達度を使う（端末から送られた値のほうが解答回数が多いとき＝まだ届いていない解答があるときは、端末の値）。おすすめ難易度は、同期後の端末のデータから画面で計算する。
- 解答ログ（`attempts.csv`）と生成の記録（`puzzles.csv`）は従来どおり書く（分析の手順は変えない）。

## 1. いまの状態

| データ | 置き場所 | 備考 |
|---|---|---|
| 参加者ID・端末キー | サーバ `logs/participants.csv` | 1つのIDは最初に使った1台の端末だけで使える |
| 出題方式（適応／固定） | サーバ `logs/conditions.csv` | 実験担当者が手で書く。無ければ適応 |
| 生成したパズル（盤面・ヒント） | **端末**（localStorage `crossword-storage`） | 別の端末では見えない |
| 解きかけの盤面 | **端末**（同上、`参加者ID::パズルID` ごと） | |
| 単元・概念・解答（Attempt） | **端末**（localStorage `learning:参加者ID`） | 到達度（既知・境界・未知）はここから計算 |
| 解答の記録 | サーバ `logs/attempts.csv` | 端末から送る（送れないときは端末にためて後で送る）。分析用で、端末に読み戻してはいない |
| 生成の記録 | サーバ `logs/puzzles.csv` | 誰に・どの語を・どの到達度で出したか |

困ること:
- 端末を変える・ブラウザのデータが消えると、到達度と過去のパズルが無くなる（解答の記録はサーバの CSV に残るが、画面には戻らない）。
- 実験担当者が、参加者ごとの進捗を画面で見られない（CSV を開くしかない）。
- 適応出題に使う到達度を端末が計算して送っているので、端末のデータが消えると出題が初心者向けに戻る。

## 2. 目標

1. 同じ参加者IDなら、どの端末でも同じ進捗・同じパズルの続きが見える。
2. 到達度の計算と適応出題をサーバ側で行う（端末から送られた値に頼らない）。
3. 実験担当者が全参加者の進捗を一覧できる（いまのダッシュボードの参加者別版＋CSV 書き出し）。
4. 端末がオフラインでも解答でき、つながったら同期する（いまの解答ログの送信待ちの仕組みを広げる）。

## 3. 保存の仕組み

**SQLite（1ファイル、`LOG_DIR/crossword.db`）** を使う。
- 参加者は20人程度、解答は1人数百件の規模なので、別のデータベースサーバは要らない。
- バックアップはファイルのコピーで済む。ノートPC1台で動かしている今の公開方法（Tailscale Funnel＋Caddy）のまま使える。
- Rust からは `sqlx`（SQLite、マイグレーション付き）を使う。

### テーブル

```
participants   id(PK), created_at, condition('adaptive'|'fixed'), passcode_hash(NULL可)
devices        participant_id, device_token, first_seen, last_seen        -- 端末の一覧（複数可）
puzzles        id(PK), participant_id, lecture_id, difficulty, recommended_difficulty,
               condition, selection('出題語リスト'|'TF-IDF'), created_at, body_json
puzzle_terms   puzzle_id, term, reading, level, zone_at_generation, on_board(bool)
progress       participant_id, puzzle_id, grid_json, updated_at            -- 解きかけの盤面
attempts       id(PK, 端末で採番), participant_id, lecture_id, puzzle_id, concept_id, term,
               client_ts, received_at, correct, mistake_count, used_hint, revealed,
               solve_time_ms, crossing_ratio
```

- 一次データは今と同じく **attempts（追記のみ）**。到達度はここから計算する（保存しない、または計算結果をキャッシュするだけ）。
- `attempts.id` は端末で付けた ID をそのまま使い、同じ ID は二重に入れない。これで、送り直しや移行のときの重複を防ぐ。
- `conditions.csv`・`puzzles.csv`・`attempts.csv` は、データベースから書き出す機能に置き換える（列はいまと同じにして、分析の手順を変えない）。

## 4. API（案）

| メソッド | パス | 内容 |
|---|---|---|
| POST | `/participants/claim` | いまと同じ（ID＋端末キー）。2台目以降は合言葉が要る（5章） |
| GET | `/participants/{id}/state` | 単元・パズル一覧・解答・解きかけの盤面をまとめて返す（端末の初回読み込み用） |
| POST | `/participants/{id}/attempts` | 解答を追加（いまの `/log/attempts` を置き換え。重複は無視） |
| PUT | `/participants/{id}/progress/{puzzleId}` | 解きかけの盤面を保存（数秒おきにまとめて送る） |
| POST | `/generate-crossword-r2` | いまと同じ。サーバが生成したパズルを `puzzles` に保存し、到達度はサーバが自分で計算する |
| GET | `/admin/participants` | 実験担当者用：参加者ごとの単元別の到達度・解答数・最終利用日 |
| GET | `/admin/export/{attempts\|puzzles}.csv` | いまの CSV と同じ列で書き出し |

`/admin/*` は、Caddy の Basic 認証とは別の担当者用パスワード（環境変数）で守る。

## 5. 本人確認（別の端末で続きをするには）

いまは「最初に使った1台」に ID を固定して、他人の ID の使い回しを防いでいる。複数の端末を許すと、ID を知っている人なら誰でもなりすませる。案は次の2つ。

- **A. 合言葉（推奨）**：ID ごとに4〜6桁の合言葉を作り、ID カードに一緒に印刷して配る。2台目以降の端末では合言葉を入れる。サーバには合言葉のハッシュだけを置く。
- **B. 担当者が端末を追加**：参加者が担当者に頼み、担当者が管理画面で「次の1回だけ別の端末を許可する」を押す。

実験の運用（ID カードを配るか、端末を変える人がどれくらいいるか）で決める。

## 6. 画面側の変更

- `LearningRepository`（`webcrossword/src/store/learningRepository.ts`）に、サーバ用の実装 `createApiRepository(participantId)` を追加する。ストアと画面はこの層の向こうを知らないので、ほとんど変えなくて済む。
- localStorage はキャッシュとして残す。サーバに届かない間の解答は、いまの送信待ちの仕組み（`services/logClient.ts`）と同じくためておき、つながったら送る。
- パズル本体と解きかけの盤面（`crosswordStore`）も、サーバから読み込むようにする。
- 適応出題では、画面が付けている語ごとの到達度（`utils/adaptive.ts` の `withLearnerState`）を送らなくてよくなる。サーバが `attempts` から計算して `TermEntry` の `zone` などに入れる。いまのサーバ側の選び方（`server/src/services/term_list.rs`）はそのまま使える。
- おすすめ難易度（`recommendDifficulty`）もサーバで計算し、`state` の中で返す。

## 7. 到達度の計算をサーバと画面でそろえる

到達度の計算は、いま画面の `utils/mastery.ts`（EMA、α=0.6、既知 ≥0.75、境界 ≥0.35）にある。サーバ（Rust）に移すときは、次のようにする。

- 計算式と定数を Rust に移し、**同じ入力→同じ結果** のテスト用データ（JSON）を1つ用意する。そのデータで、TypeScript と Rust の両方のテストを回す。
- 移行が済んだら、画面はサーバが返した到達度を表示するだけにする（ダッシュボードの計算は残してもよい）。

## 8. 移行（端末にある今のデータ）

1. サーバ版に切り替えた最初の読み込みで、端末の `learning:参加者ID` とパズルを一度だけサーバへ送る（`attempts.id` で重複を除く）。
2. サーバに既にある CSV（`attempts.csv`）は、端末のデータが無くなった参加者のための予備として、データベースに取り込むスクリプトを用意する。CSV にはパズル本体が無いので、取り込めるのは解答と到達度だけ。
3. 送り終えた端末には「サーバに保存済み」の印を付け、以後はサーバを正とする。

## 9. 進める順番（目安）

1. SQLite と `attempts` の保存・CSV 書き出し（いまの `/log/attempts` を置き換える。画面の変更は小さい）
2. 到達度計算の Rust 版と、そろっていることを確かめるテスト
3. 適応出題・おすすめ難易度をサーバ側の到達度で行う
4. `GET /state` と `createApiRepository`、パズル・解きかけの盤面の保存（別の端末で続きができる）
5. 本人確認（合言葉または担当者による追加）
6. 担当者用の一覧画面

1〜3 だけでも「端末のデータが消えても出題が戻らない」「担当者がデータベースから集計できる」は実現できる。
