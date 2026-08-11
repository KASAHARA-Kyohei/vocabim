# vocabim

`vocabim` は、Notionの英単語データベースをローカルSQLiteへ同期し、Vim風のキー操作で素早く復習する軽量TUIアプリです。

通常の復習時はローカルDBだけを読むため、Notionへの通信は行いません。

## 必要環境

- Rust 1.85以上（2024 edition対応）
- Notion Integration Token
- Notionの「金のフレーズ」DatabaseをIntegrationへ共有する権限

## ビルド

```bash
cargo build --release
```

実行ファイルは `target/release/vocabim` に作成されます。開発中は `cargo run -- ...` でも実行できます。

## Notionの設定

1. Notion Developer PortalでIntegrationを作成し、**Read content** capabilityを有効にします。
2. Notionの「金のフレーズ」Databaseを開き、右上の `...` → `Add connections` から、そのIntegrationを共有します。
3. Tokenを環境変数へ設定します。

```bash
export NOTION_TOKEN="secret_xxx"
```

毎回設定したくない場合は、使用しているシェルの設定ファイル（例: `~/.zshrc`）へ同じ行を追加してください。TokenはソースコードやGitへ保存しないでください。

対象のData Source IDはアプリに設定済みです。

```text
c932e11b-8631-83c8-8d0d-07144d1f9846
```

## 同期

Notionから全単語を取得し、SQLiteへ追加・更新します。

```bash
vocabim sync
```

開発中は次のように実行できます。

```bash
cargo run -- sync
```

Notionで削除・ゴミ箱移動された単語をローカルから削除する処理は、MVPでは行いません。

## 復習

SQLiteに同期済みの単語だけを使ってTUIを起動します。単語は起動するたびにランダムな順序で表示されます。

```bash
vocabim
```

開発中:

```bash
cargo run
```

単語がまだない場合は、先に `vocabim sync` を実行してください。

## キー操作

| キー | 操作 |
| --- | --- |
| `j` | 次の単語 |
| `k` | 前の単語 |
| `Space` | 答えの表示・非表示 |
| `1` | Again（0点・Got itまでリトライ） |
| `2` | Hard（5点・Got itまでリトライ） |
| `3` | Got it（10点＋コンボボーナス） |
| `f` | Finish（途中でも結果を表示） |
| `v` | 結果画面からAgain/Hardの単語を復習 |
| `r` | 結果画面から新しいセッションを開始 |
| `q` | 終了 |

単語の先頭・末尾では、反対側へ循環します。次の単語へ移動すると答えは再び非表示になります。

画面上部には現在位置と全単語数を表示します。答えには意味・品詞・重要度・例文・一言コメントのうち、Notionに登録済みの項目だけを表示します。

答えを表示した後に3段階で自己評価すると、点数とGot itの連続コンボを記録します。AgainまたはHardにした単語は通常ラウンドの後に復習ラウンドへ入り、Got itになるまで繰り返し出題されます。復習中の評価は得点・ランクに加算されません。途中で `f` を押した場合も、その時点の結果を表示します。結果画面で `v` を押すと、FinishまでにAgainまたはHardにした単語だけを復習できます。未回答の単語は復習・ランク計算の対象に含めません。スコアは現在のセッション内だけで保持し、SQLiteやNotionには保存しません。

## SQLiteの保存場所

- macOS: `~/Library/Application Support/vocabim/vocabim.sqlite3`
- Linuxなど: OSのローカルデータディレクトリ配下の `vocabim/vocabim.sqlite3`

## 今後追加できそうな機能

- 重要度・試験別・間違えた回数での絞り込み
- ランダム出題と復習順の最適化
- セッション結果・自己ベスト・学習履歴の保存
- Notionへの学習結果の書き戻し
- 同期時の削除済みレコードの整理
