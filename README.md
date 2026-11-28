# Nape Layer HUD

Keychron Nape Pro のレイヤーを画面上に表示する Rust + Tauri 2 の常駐 HUD。HTML/CSS/JS は表示のみ。Keychron とは無関係の非公式プロトタイプです。

## ダウンロード・起動（Windows 10/11 x64）

[GitHub Releases](https://github.com/ivgtr/nape-layer-hud-rust/releases) のバージョン付き Release から **nape-layer-hud-win-x64.exe** を取得し、ダブルクリック。インストーラー、Rust、Node.js、設定ファイルの事前準備は不要です。標準の WebView2 Runtime が必要です（未導入の PC は [Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/) から取得）。未署名のため SmartScreen が警告する場合があります。実行前に SHA256SUMS.txt と照合し、Defender で確認してください。

起動すると通知領域に常駐します。右クリック → 現在の表示、手動同期、リセット、終了。HUD はマウスがあるモニターに表示し、既定では2秒で消えます。初回に設定を自動生成します。

## Bluetooth の制約

現在の監視対象は VID 3434 / PID 0440・D026 の FF60/61 ベンダー HID 面のみ。Bluetooth のファームウェアがこの面を公開しない場合、レイヤーを直接取得できません。タスクトレイの FF60/61 not found や valid A3 カウンターで診断してください。USB/2.4GHz と比較できます。手動表示、F13–F20 は本体の状態ではなく推定値です。MO の追従も未検証です。

設定は通常 Windows の %APPDATA%\local.nape.layerhud\config.json。終了してから編集し、再起動します。layerNames（8個の文字列）、displaySeconds、enableFunctionKeys を変更できます。Fキー方式は既定で無効。全キーボードに影響するグローバルショートカットのため、必要な場合だけ有効にします。Nape Pro が該当 F キーを送る設定は別途必要です。

本アプリは HID 出力・設定変更、ネットワーク通信機能、入力ログ記録、ドライバー導入を行いません。hidapi のハンドル取得権限は OS に依存します。複数デバイス同時利用は未検証です。

## 開発

Rust stable、MSVC C++ Build Tools、WebView2 が必要です。Node/npm は不要です。

```powershell
cargo generate-lockfile # Cargo.lock がない場合のみ
cargo test --locked
cargo run --locked
cargo build --release --locked
.\target\release\nape-layer-hud.exe
```

UI は custom-protocol feature により実行ファイルに内蔵されます。Windows x64 以外は CI 未検証です。

## CI / Release

[Actions](https://github.com/ivgtr/nape-layer-hud-rust/actions) で PR・main・v* タグ・手動実行時に Windows x64 をビルド。テスト、リリース EXE の --self-test（GUI/実機を起動しない）、SHA-256 計算を行い、成果物をアップロードします。初回は Cargo.lock を生成し、以降ロックファイルがあれば --locked で固定します。生成した Cargo.lock は成果物にも含めます。再現性のため初回成功後にリポジトリへコミットすることを推奨します。

main への push または main での手動実行は Cargo.toml のバージョンに対応する Release が未作成なら、プレリリースを自動作成します。既存 Release は上書きしません。次回公開は Cargo.toml と tauri.conf.json の version を同時に更新してください。v* タグのビルドはバージョン一致を必須とします。Release には exe、SHA256SUMS.txt、ビルド時 Cargo.lock を添付します。ソースからの自動ビルドであり、署名・GUI/実機検証は別途必要です。

## 参考

[nape-hud](https://github.com/Yucky39/nape-hud) の公開された通信仕様と UI を参考にした独立実装です。元のコードの転載はしていません。
