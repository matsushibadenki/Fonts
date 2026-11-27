# 外部依存の安定版更新 — 2026-11-23

## 範囲・保持

開始時の作業ツリーはクリーン。適用対象のAGENTS.mdファイルはなく、チャットの指示を適用。npm公式latest、crates.io max_stable_version、Cargo index、上流のリリース・変更履歴で確認した。プレリリースを除外し、Tauri 2 + Rust Document/State/Renderer、wgpu、大容量データのRust/GPU保持、三言語を維持する。

## 互換性

- Tauri 2.12.5 → 2.12.7、tauri-build 2.7.4 → 2.7.6、JS API 2.12.4 → 2.12.5、CLI 2.12.4 → 2.12.6。2.12.6累積のmacOS restart時のfocus挙動、Linux touch resize、Windows resourceの絶対パス・アクセシビリティ修正、CLIの開発server HTML処理等を確認。アプリの既存API／設定に追加変更は不要。
- HarfBuzz 15.1.0 → 15.2.0。旧公式アーカイブの既存SHA-256を照合し、旧vendor src全体と一致してから、新公式srcとCOPYING/AUTHORSへ更新。wrapper／build.rs／FreeTypeの独自修正とライセンスを保持。
- HarfBuzzのGSUB／GPOS、縦組み・FreeType原点、CFF2 FDSelect format 4、可変・subsetting修正を確認。CFF/CFF2の.notdef輪郭を既定で除去する変更に対し、既存wrapperはヒント除去・可変変換ともNOTDEF_OUTLINEを設定済みで保持される。NO_HINTINGを必要なfontで無視する変更はglyf依存の検査であり、CFF専用bridgeは対象外。TrueType命令除去は既存Rust経路のまま。上流work limit拡張はアプリ側の明示的な入力・出力上限を解除しない。
- Vite 8.3.6 → 8.3.8。transform hookのmeta、inline worker asset、設定native loader、CSS等の修正を取り込み、既存設定を検証。pollster 1.0.1 → 1.0.3、UUID 1.29.2 → 1.29.3と互換範囲の間接依存も更新。jiff 1.x追加は上流依存解決の結果で、直接依存の強制overrideは行わない。
- FreeType 2.15.0、未コンパイルlibpng 1.6.59、zlib 1.4／libz-sys 1.1.33、未使用zlib-ng 2.3.3、ttfautohint 1.8.4、psautohint 2.4.0は公式stableと一致し維持。FontForge stableは20251009で、runtime／配布依存へ追加しない。

## 見送り

- Rolldown最新1.3.3はVite 8.3.8の~1.2.18要求と非互換。1.2.19のWASI binding経由beta依存も避け、既存stable 1.2.18を保持。@oxc-project/typesは整合する0.156.0を保持。PostCSSのnanoid 3.x制約に対して6.xを強制しない。
- 更新後cargo update --dry-run --verboseは変更0。generic-array 0.14.7、toml 0.8.2、toml_datetime 0.6.3、toml_edit 0.20.2は上流厳密制約のため維持。
- 未導入optional peerは追加せず、OS bindingはlockを更新するがホストmacOS arm64以外の実行成功とは扱わない。

## Cargo.lock全差分

| 項目 | 更新前 | 更新後 |
| --- | --- | --- |
| bytes | 1.12.1 | 1.12.2 |
| cc | 1.11.2 | 1.11.3 |
| filetime | 0.2.29 | 0.2.30 |
| form_urlencoded | 1.2.2 | 1.2.3 |
| hashbrown | 0.12.3, 0.16.1, 0.17.1 | 0.12.3, 0.16.1, 0.17.2 |
| jiff | 0.2.46 | 0.2.46, 1.0.2 |
| jiff-core | 0.1.8 | 0.1.8, 1.0.1 |
| jiff-static | 0.2.46 | 0.2.46, 1.0.2 |
| jiff-tzdb | 0.1.10 | 0.1.10, 1.0.0 |
| jiff-tzdb-platform | 0.1.3 | 0.1.3, 1.0.0 |
| pin-project-lite | 0.2.17 | 0.2.18 |
| plist | 1.10.3 | 1.10.4 |
| pollster | 1.0.1 | 1.0.3 |
| regex | 1.13.1 | 1.13.2 |
| regex-automata | 0.4.18 | 0.4.19 |
| regex-syntax | 0.8.11 | 0.8.12 |
| serde_with | 3.24.0 | 3.25.0 |
| serde_with_macros | 3.24.0 | 3.25.0 |
| smallvec | 1.16.5 | 1.16.6 |
| tao | 0.37.2 | 0.37.3 |
| tauri | 2.12.5 | 2.12.7 |
| tauri-build | 2.7.4 | 2.7.6 |
| tauri-codegen | 2.7.4 | 2.7.6 |
| tauri-macros | 2.7.4 | 2.7.6 |
| tauri-plugin | 2.7.2 | 2.7.4 |
| tauri-runtime | 2.12.2 | 2.12.4 |
| tauri-runtime-wry | 2.12.3 | 2.12.5 |
| tauri-utils | 2.10.2 | 2.10.4 |
| toml | 0.8.2, 1.2.1+spec-1.1.0 | 0.8.2, 1.2.2+spec-1.1.0 |
| toml_edit | 0.19.15, 0.20.2, 0.25.19+spec-1.1.0 | 0.19.15, 0.20.2, 0.25.20+spec-1.1.0 |
| toml_parser | 1.1.5+spec-1.1.0 | 1.1.6+spec-1.1.0 |
| url | 2.5.8 | 2.5.9 |
| uuid | 1.29.2 | 1.29.3 |
| walkdir | 2.5.0 | 2.5.1 |
| wry | 0.57.2 | 0.57.3 |
| zerocopy | 0.8.63 | 0.8.64 |
| zerocopy-derive | 0.8.63 | 0.8.64 |
| zeroize | 1.9.1 | 1.9.2 |
| zip | 9.6.0 | 9.8.1 |

## npm lock全差分

| 項目 | 更新前 | 更新後 |
| --- | --- | --- |
| node_modules/@tauri-apps/api | 2.12.4 | 2.12.5 |
| node_modules/@tauri-apps/cli | 2.12.4 | 2.12.6 |
| node_modules/@tauri-apps/cli-darwin-arm64 | 2.12.4 | 2.12.6 |
| node_modules/@tauri-apps/cli-darwin-x64 | 2.12.4 | 2.12.6 |
| node_modules/@tauri-apps/cli-linux-arm-gnueabihf | 2.12.4 | 2.12.6 |
| node_modules/@tauri-apps/cli-linux-arm64-gnu | 2.12.4 | 2.12.6 |
| node_modules/@tauri-apps/cli-linux-arm64-musl | 2.12.4 | 2.12.6 |
| node_modules/@tauri-apps/cli-linux-riscv64-gnu | 2.12.4 | 2.12.6 |
| node_modules/@tauri-apps/cli-linux-x64-gnu | 2.12.4 | 2.12.6 |
| node_modules/@tauri-apps/cli-linux-x64-musl | 2.12.4 | 2.12.6 |
| node_modules/@tauri-apps/cli-win32-arm64-msvc | 2.12.4 | 2.12.6 |
| node_modules/@tauri-apps/cli-win32-ia32-msvc | 2.12.4 | 2.12.6 |
| node_modules/@tauri-apps/cli-win32-x64-msvc | 2.12.4 | 2.12.6 |
| node_modules/csstype | 3.2.3 | 3.2.4 |
| node_modules/source-map-js | 1.2.2 | 1.2.4 |
| node_modules/vite | 8.3.6 | 8.3.8 |

## 公式根拠

- [npm registry](https://registry.npmjs.org/)、[crates.io](https://crates.io/)、[Cargo index](https://index.crates.io/)。
- [Tauri 2.12.7](https://github.com/tauri-apps/tauri/releases/tag/tauri-v2.12.7)、[累積2.12.6](https://github.com/tauri-apps/tauri/releases/tag/tauri-v2.12.6)、[tauri-build 2.7.6](https://github.com/tauri-apps/tauri/releases/tag/tauri-build-v2.7.6)、[CLI 2.12.6](https://github.com/tauri-apps/tauri/releases/tag/tauri-cli-v2.12.6)。
- [HarfBuzz 15.2.0](https://github.com/harfbuzz/harfbuzz/releases/tag/15.2.0)と公式配布NEWS、[出典とSHA-256](../vendor/font-hinting/manifest.json)。
- [Vite 8.3.8](https://github.com/vitejs/vite/releases/tag/v8.3.8)、[累積8.3.7](https://github.com/vitejs/vite/releases/tag/v8.3.7)、[RolldownのVite互換性注意](https://github.com/rolldown/rolldown/releases/tag/v1.3.0)。
- [FreeType](https://freetype.org/)、[libpng](https://libpng.org/pub/png/libpng.html)、[zlib](https://zlib.net/)、[zlib-ng](https://github.com/zlib-ng/zlib-ng/releases/latest)、[ttfautohint](https://freetype.org/ttfautohint/)、[psautohint](https://github.com/adobe-type-tools/psautohint/releases/latest)、[FontForge](https://github.com/fontforge/fontforge/releases/latest)。

## 実測した検証

- 🟢 [Done] `npm run build`：TypeScript／Vite 8.3.8成功。既存メインチャンク500 kB超のサイズ警告は残る。npm監査0件。最終npm lockにプレリリース版はない。
- 🟢 [Done] 配布関連Pythonテスト9件成功。
- 🟢 [Done] ライセンス再生成：Rust612件、npm81件、MPL未改変ソース7件。docs用／配布用一覧の一致、最終lockfileのSHA-256一致を確認。新HarfBuzzの公式アーカイブSHA-256はmanifestへ保存。
- 🟢 [Done] Rust整形検査とvendorを除く `git diff --check`：成功。上流vendorの空白は原本一致を優先して保持。
- ⭕️ [Pending] Windows/Linux実機、GUI操作、複数DPI、署名付き配布物・公証・実更新インストール。この環境で未検証の事項は保留。

- 🟢 [Done] 最終構成の `cargo check --workspace --all-targets --locked`：成功。新HarfBuzz src全体と公式展開ソースのバイト一致も確認した。
- 🟢 [Done] `cargo test --workspace --locked`：583件成功、失敗0、既存18件ignore。フォント入出力、WOFF2、CFF/CID、可変・複数マスター、カラー、自動ヒント、zlib実リンクとgzip描画、保存・変換の回帰を含む。
- 🟢 [Done] `cargo test -p font-renderer --locked -- --ignored`：実Metal GPUの17件成功。SVG／COLR、palette、縦組み、可変マスター、参照画像、穴、thumbnail等を確認。
- 🟢 [Done] `cargo clippy --workspace --all-targets --locked --no-deps -- -D warnings`：成功。
