# コードからの自動抽出の基幹部分の試作

このプログラムは、既存の解析器の結果を共通の形式に変換するプログラムに解析を依頼し、受け取った結果を保存して CI の判定を出力する。共通の形式に変換するプログラムを「接続プログラム」と呼び、依頼と保存と判定を担当する側を「基幹部分」と呼ぶ。接続プログラムは、宣言、参照、API の呼び出し、API の入口を「断片」と呼ぶ単位で返す。[DISC-4 コードからの自動抽出](../../discussions/3-internal-representation/DISC-4-code-extraction.md)の案を確認するための試作であり、形式は確定していない。

次の表に、ファイルとその内容を示す。

| ファイル | 内容 |
|---|---|
| `proto/connector.proto` | 基幹部分と接続プログラムの間の受け渡しの形式 |
| `proto/store.proto` | 基幹部分が結果を保存する形式 |
| `src/session.rs` | 接続プログラムの起動と結果の形式の確認 |
| `src/run.rs`、`src/store.rs` | ファイルごとの結果の差し替えと保存 |
| `src/judge.rs` | 呼び出しと入口の対応付けと CI の判定 |
| `src/bin/mock_connector.rs` | 決まった断片を返す模擬の接続プログラム |
| `examples/mock/` | 模擬の接続プログラムを使用する設定の例 |

## ビルドと試験

ビルドと試験は Rust の 1.100.1 で確認した。Protobuf の定義は cargo の依存である `protox` が読み取るため、`protoc` の導入は不要である。コマンドはこのディレクトリで実行する。

```sh
cargo build
cargo test
```

## 起動の方法

```sh
cargo run -- run --config examples/mock/analysis.json --store target/store --environment production
cargo run -- show --store target/store --environment production --project app
```

`run` は解析と判定を実行し、判定を JSON で標準出力に出力する。`--report <ファイル>` を指定した場合は、判定をファイルに出力する。終了コードは、通過が 0、CI のエラーが 1、設定または使い方の誤りが 2 である。`show` は保存した結果を表示する。

`--target <プロジェクト>:<ファイル>` を指定した場合は、そのファイルだけを解析し、ほかのファイルには保存した結果を使用する。依存関係に基づいて影響範囲を計算する処理は実装していないため、このオプションは差し替えを確認するためだけに使用する。

設定の形式は `examples/mock/analysis.json` と `src/config.rs` に示す。`root` は設定ファイルの場所からの相対パスで記載し、`sources`、`exclude`、`config_files` は `root` からの相対パスで記載する。接続プログラムは設定ファイルの場所で起動する。接続プログラムごとの設定は `options` に記載し、依頼の `options_json` で渡す。

## 接続プログラムの作成方法

接続プログラムは、`proto/connector.proto` から各言語のコードを生成し、標準入出力でメッセージを受け渡す。各メッセージの前にはバイト数を varint で付ける。Protobuf の各言語の部品では delimited または length-prefixed と呼ばれる形式である。標準出力は受け渡しだけに使用し、実行の記録は標準エラー出力に出力する。

処理の順序は以下である。

1. 接続プログラムは起動後に `Hello` を送り、受け渡しの形式の版と取得できる断片の種類を通知する。
2. 基幹部分は `AnalyzeRequest` を 1 件送り、標準入力を閉じる。
3. 接続プログラムは、`target_files` のファイルごとに `ResultChunk` を 0 件以上送り、続けて `OwnerEnd` を送る。断片がないファイルにも `OwnerEnd` を送る。
4. 接続プログラムは、すべてのファイルの結果を送った後に `RunEnd` を送り、終了コード 0 で終了する。

接続プログラムが守る条件は以下である。

- `OwnerEnd` の `coverage` には、依頼された断片の種類のすべてについて解析の状態を記載する。
- すべての断片に、規則の名前と元のファイルの位置を根拠として付ける。位置は UTF-8 のバイト位置とし、`content_digest` には依頼の値を記載する。
- 解析が完了してもコードから決まらない場合は `UNKNOWN` を、解析の失敗や依存パッケージの不足で調べられない場合は `UNAVAILABLE` を使用する。
- 結果には、日時、絶対パス、実行ごとに変わる値を含めない。

基幹部分は、条件に合わないファイルの結果を採用せず、解析の失敗として扱う。

## 判定

次の表に、判定の分類と CI の結果を示す。`recorded` は、報告に記載して通過させる判定である。

| 分類 | 結果 | 場面 |
|---|---|---|
| `connection_resolved`、`connection_conditional` | `pass` | 一つに、または条件ごとに確定した API の接続先 |
| `connection_missing` | `error` | 合う API の入口の不在 |
| `connection_undetermined` | `error` | 候補を限定できない接続先、または確定しない候補の範囲 |
| `connection_unavailable`、`field_unavailable`、`reference_unavailable` | `error` | 解析の未完了による判定の不可 |
| `analysis_failed` | `error` | 解析の失敗、途切れた結果、形式の誤り |
| `dependency_missing` | `error` | 依存パッケージの不足 |
| `analysis_unsupported` | `error` | 未対応の記法、断片の種類、形式の版 |
| `field_undetermined`、`reference_undetermined` | `recorded` | コードから決まらない入力と出力の項目、または API の呼び出し以外の参照先 |
| `excluded`、`diagnostic` | `recorded` | 設定で指定した対象外のファイル、接続プログラムの診断 |

結果は `<保存先>/<環境>/latest/` に保存する。プロジェクトのすべての解析が完了した場合に限り、次回の比較の基準である `baseline/` も更新する。
