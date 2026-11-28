# Nape Layer HUD

Keychron Nape Pro のレイヤーを画面に表示する常駐 HUD。Rust / Tauri 2 製。

## Install

[Releases](https://github.com/ivgtr/nape-layer-hud-rust/releases) から `nape-layer-hud-win-x64.exe` をダウンロードして起動。

- Windows 10/11 x64 / WebView2 Runtime
- インストール不要（未署名）

## Usage

- レイヤー切替時に HUD を表示
- タスクトレイから現在の表示・手動同期・終了
- USB / 2.4GHz 対応予定。Bluetooth の直接検出と実機動作は未検証

## Configuration

`%APPDATA%\local.nape.layerhud\config.json`（初回起動時に生成）

| Key | Description |
| --- | --- |
| `layerNames` | レイヤー名（8個） |
| `displaySeconds` | HUD の表示時間 |
| `enableFunctionKeys` | F13–F20 による手動同期（既定: false） |

設定変更後は再起動。Fキー方式は本体の状態を直接取得するものではありません。

## Development

Rust stable / MSVC Build Tools / WebView2

```sh
cargo test
cargo run
cargo build --release
```

`Cargo.toml` と `tauri.conf.json` のバージョンを更新して main に push すると、Actions がビルド・Release 公開を行います。
