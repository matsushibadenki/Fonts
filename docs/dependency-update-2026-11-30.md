# 外部依存の安定版更新 — 2026-11-30

## 範囲・保持

開始時の作業ツリーはクリーン。適用対象のAGENTS.mdは見つからず、チャットの指示を適用。全直接依存はnpm公式latest／crates.io max_stable_version、間接依存はCargo公式index・npm公式定義で確認。beta／RC／nightlyを除外し、Tauri 2 + Rust Document/State/Renderer、wgpu、Rust/GPUでの大容量データ保持、三言語を維持する。グローバル開発ツールは変更しない。

## 互換性・判断

- Tauri 2.12.7 → 2.13.0、tauri-build 2.7.6 → 2.8.0、JS API 2.12.5 → 2.13.0、CLI 2.12.6 → 2.13.0。macOSのmain-thread context lifetime修正、window終了後のmenu handler保持修正、tauri://localhost/の末尾slash、profile API移行、Linux GTK依存刷新とLinuxメディア対応、Windows keyboard設定等を確認。既存コードは非推奨dataStoreIdentifier等や完全一致のtauri://localhost文字列に依存せず、追加API／設定変更は不要だった。生成ACL・デスクトップ／macOS schemaを新版の生成結果へ更新。アプリのcapabilities設定は変更しない。
- TauriのMSRV 1.92に対しRust 1.99.1で検証。Android／iOS向け新機能は導入せず、Windows/Linux実行はPending。LinuxのGStreamer plugin配布など新しい上流packaging挙動も、macOS検査の成功で他OS検証済みとはしない。
- Vite 8.3.8 → 8.4.0、Rolldown 1.2.18 → 1.3.4、@oxc-project/types 0.156.0 → 0.160.0。旧Viteで非互換だった1.3系がVite 8.4の~1.3.2要求となったため採用。1.3.4のWASI bindingも旧@emnapi beta依存を持たず、最終npm lockにプレリリースはない。新config loader／CSS／worker等の変更を確認し、既存シンプルなVite設定は変更不要。全OS bindingのlockを揃える。
- @types/react 19.3.0 → 19.3.3、PostCSS 8.5.33 → 8.5.34、source-map-js 1.2.4 → 1.3.0。sha2 0.11.1 → 0.11.2は両直接利用側を揃え、i_overlay 9.2.0 → 9.2.1も適用。Rust／npmの間接依存を互換範囲で更新。
- FreeType 2.15.0、HarfBuzz 15.2.0、未コンパイルlibpng 1.6.59、zlib 1.4／libz-sys 1.1.33、未使用zlib-ng 2.3.3、ttfautohint 1.8.4、psautohint 2.4.0は公式stableと一致し維持。vendorソース、独自MVAR修正、静的リンク、ライセンス表示を保持。FontForgeの公式stableは20251009、runtime／配布へ追加しない。

## 見送り

- 更新後cargo update --dry-run --verboseは変更0。target-lexicon 0.13.5（候補0.13.6）はcfg-expr 0.20.11の=0.13.5要求（Linux system-deps配下）で維持。以前のgeneric-array／旧tomlの制約はTauri上流更新に伴い解消された。
- nanoid 3.3.20 → 6.0.2はPostCSSの3.x制約により強制overrideを見送る。その他の未導入optional peerは追加しない。OS別bindingは全てホストに導入する意味ではない。

## Cargo.lockの全差分

| 項目 | 更新前 | 更新後 |
| --- | --- | --- |
| allocator-api2 | 0.2.21 | 0.2.22 |
| anyhow | 1.0.104 | 1.0.105 |
| arrayvec | 0.7.8 | 0.7.9 |
| async-channel | — | 2.5.0 |
| atk | 0.18.2 | 0.19.0 |
| atk-sys | 0.18.2 | 0.19.0 |
| bit-set | 0.10.0, 0.11.1, 0.8.0 | 0.10.0, 0.11.1 |
| bit-vec | 0.10.2, 0.8.0, 0.9.1 | 0.10.2, 0.9.1 |
| bitflags | 1.3.2, 2.13.2 | 2.13.2 |
| block-buffer | 0.10.4, 0.12.1 | 0.12.1 |
| brotli-decompressor | 5.0.3, 6.3.2 | 5.0.3, 6.4.1 |
| cairo-rs | 0.18.5 | 0.22.11 |
| cairo-sys-rs | 0.18.2 | 0.22.9 |
| cargo-platform | 0.1.9 | 0.3.3 |
| cargo_metadata | 0.19.2 | 0.23.1 |
| cc | 1.11.3 | 1.12.0 |
| cfg-expr | 0.15.8 | 0.20.11 |
| concurrent-queue | — | 2.5.0 |
| constant_time_eq | 0.6.1 | 0.6.2 |
| cookie | 0.18.2 | 0.18.3 |
| cpufeatures | 0.2.17, 0.3.1 | 0.3.1 |
| crc32fast | 1.5.5 | 1.5.6 |
| crypto-common | 0.1.7, 0.2.2 | 0.2.2 |
| cssparser | 0.37.0, 0.38.0 | 0.38.0 |
| digest | 0.10.7, 0.11.3 | 0.11.3 |
| dom_query | 0.28.0, 0.29.0 | 0.30.0 |
| event-listener | — | 5.4.2 |
| event-listener-strategy | — | 0.5.4 |
| find-msvc-tools | 0.1.15 | 0.1.16 |
| gdk | 0.18.2 | 0.19.0 |
| gdk-pixbuf | 0.18.5 | 0.22.11 |
| gdk-pixbuf-sys | 0.18.0 | 0.22.9 |
| gdk-sys | 0.18.2 | 0.19.0 |
| gdkwayland-sys | 0.18.2 | 0.19.0 |
| gdkx11 | 0.18.2 | 0.19.0 |
| gdkx11-sys | 0.18.2 | 0.19.0 |
| generic-array | 0.14.7 | — |
| gio | 0.18.4 | 0.22.11 |
| gio-sys | 0.18.1 | 0.22.11 |
| glib | 0.18.5 | 0.22.11 |
| glib-macros | 0.18.5 | 0.22.11 |
| glib-sys | 0.18.1 | 0.22.11 |
| gobject-sys | 0.18.0 | 0.22.9 |
| gtk | 0.18.2 | 0.19.0 |
| gtk-sys | 0.18.2 | 0.19.0 |
| gtk3-macros | 0.18.2 | 0.19.0 |
| heck | 0.4.1, 0.5.0 | 0.5.0 |
| html5ever | 0.39.0, 0.40.1 | 0.40.1 |
| hyper | 1.12.0 | 1.13.0 |
| i_overlay | 9.2.0 | 9.2.1 |
| ipnet | 2.12.2 | 2.12.3 |
| javascriptcore-rs | 1.1.2 | 2.0.0 |
| javascriptcore-rs-sys | 1.1.1 | 2.0.0 |
| jiff | 0.2.46, 1.0.2 | 0.2.46, 1.0.3 |
| jiff-core | 0.1.8, 1.0.1 | 0.1.8, 1.0.2 |
| jiff-static | 0.2.46, 1.0.2 | 0.2.46, 1.0.3 |
| json-patch | 4.2.0 | 5.0.0 |
| jsonptr | 0.7.1 | 0.8.2 |
| libappindicator | 0.9.0 | 0.10.0 |
| libappindicator-sys | 0.9.0 | 0.10.0 |
| libloading | 0.7.4, 0.8.9 | 0.8.9, 0.9.1 |
| litrs | 1.0.1 | 1.1.0 |
| markup5ever | 0.39.0, 0.40.0 | 0.40.0 |
| muda | 0.20.0 | 0.22.0 |
| pango | 0.18.3 | 0.22.9 |
| pango-sys | 0.18.0 | 0.22.11 |
| parking | — | 2.2.1 |
| phf | 0.13.1, 0.14.0 | 0.14.0 |
| phf_codegen | 0.13.1, 0.14.0 | 0.14.0 |
| phf_generator | 0.13.1, 0.14.0 | 0.14.0 |
| phf_macros | 0.13.1, 0.14.0 | 0.14.0 |
| phf_shared | 0.13.1, 0.14.0 | 0.14.0 |
| plist | 1.10.4 | 1.10.5 |
| proc-macro-crate | 1.3.1, 2.0.2, 3.5.0 | 3.5.0 |
| proc-macro-error | 1.0.4 | — |
| proc-macro-error-attr | 1.0.4 | — |
| rangemap | 1.8.0 | 1.9.0 |
| selectors | 0.38.0, 0.41.0 | 0.41.0 |
| serde_spanned | 0.6.9, 1.1.3 | 1.1.3 |
| servo_arc | 0.4.3, 0.5.0 | 0.5.0 |
| sha2 | 0.10.9, 0.11.1 | 0.11.2 |
| soup3 | 0.5.0 | 0.9.0 |
| soup3-sys | 0.5.0 | 0.9.0 |
| string_cache | 0.11.0, 0.9.0 | 0.11.0 |
| string_cache_codegen | 0.11.2, 0.6.1 | 0.11.2 |
| syn | 1.0.109, 2.0.119, 3.0.10 | 2.0.119, 3.0.10 |
| system-deps | 6.2.2 | 7.0.8, 9.0.1 |
| tao | 0.37.3 | 0.38.0 |
| target-lexicon | 0.12.16 | 0.13.5 |
| tauri | 2.12.7 | 2.13.0 |
| tauri-build | 2.7.6 | 2.8.0 |
| tauri-codegen | 2.7.6 | 2.8.0 |
| tauri-macros | 2.7.6 | 2.8.0 |
| tauri-plugin | 2.7.4 | 2.8.0 |
| tauri-runtime | 2.12.4 | 2.13.0 |
| tauri-runtime-wry | 2.12.5 | 2.13.0 |
| tauri-utils | 2.10.4 | 2.11.0 |
| toml | 0.8.2, 1.2.2+spec-1.1.0 | 1.2.3+spec-1.1.0 |
| toml_datetime | 0.6.3, 1.1.3+spec-1.1.0 | 1.1.3+spec-1.1.0 |
| toml_edit | 0.19.15, 0.20.2, 0.25.20+spec-1.1.0 | 0.25.21+spec-1.1.0 |
| toml_parser | 1.1.6+spec-1.1.0 | 1.1.7+spec-1.1.0 |
| tray-icon | 0.25.1 | 0.27.0 |
| web_atoms | 0.2.6, 0.3.0 | 0.3.0 |
| webkit2gtk | 2.0.2 | 3.0.0 |
| webkit2gtk-sys | 2.0.2 | 3.0.0 |
| winnow | 0.5.40, 1.0.5 | 1.0.5 |
| wry | 0.57.3 | 0.58.2 |
| zerocopy | 0.8.64 | 0.8.66 |
| zerocopy-derive | 0.8.64 | 0.8.66 |
| zip | 9.8.1 | 9.9.0 |
| zlib-rs | 0.6.8 | 0.6.9 |
| zune-core | 0.5.3 | 0.5.4 |

## package-lock.jsonの全差分

| 項目 | 更新前 | 更新後 |
| --- | --- | --- |
| node_modules/@oxc-project/types | 0.156.0 | 0.160.0 |
| node_modules/@rolldown/binding-android-arm-eabi | 1.2.18 | 1.3.4 |
| node_modules/@rolldown/binding-android-arm64 | 1.2.18 | 1.3.4 |
| node_modules/@rolldown/binding-darwin-arm64 | 1.2.18 | 1.3.4 |
| node_modules/@rolldown/binding-darwin-x64 | 1.2.18 | 1.3.4 |
| node_modules/@rolldown/binding-freebsd-x64 | 1.2.18 | 1.3.4 |
| node_modules/@rolldown/binding-linux-arm-gnueabihf | 1.2.18 | 1.3.4 |
| node_modules/@rolldown/binding-linux-arm64-gnu | 1.2.18 | 1.3.4 |
| node_modules/@rolldown/binding-linux-arm64-musl | 1.2.18 | 1.3.4 |
| node_modules/@rolldown/binding-linux-ppc64-gnu | 1.2.18 | 1.3.4 |
| node_modules/@rolldown/binding-linux-s390x-gnu | 1.2.18 | 1.3.4 |
| node_modules/@rolldown/binding-linux-x64-gnu | 1.2.18 | 1.3.4 |
| node_modules/@rolldown/binding-linux-x64-musl | 1.2.18 | 1.3.4 |
| node_modules/@rolldown/binding-openharmony-arm64 | 1.2.18 | 1.3.4 |
| node_modules/@rolldown/binding-wasm32-wasi | — | 1.3.4 |
| node_modules/@rolldown/binding-win32-arm64-msvc | 1.2.18 | 1.3.4 |
| node_modules/@rolldown/binding-win32-x64-msvc | 1.2.18 | 1.3.4 |
| node_modules/@tauri-apps/api | 2.12.5 | 2.13.0 |
| node_modules/@tauri-apps/cli | 2.12.6 | 2.13.0 |
| node_modules/@tauri-apps/cli-darwin-arm64 | 2.12.6 | 2.13.0 |
| node_modules/@tauri-apps/cli-darwin-x64 | 2.12.6 | 2.13.0 |
| node_modules/@tauri-apps/cli-linux-arm-gnueabihf | 2.12.6 | 2.13.0 |
| node_modules/@tauri-apps/cli-linux-arm64-gnu | 2.12.6 | 2.13.0 |
| node_modules/@tauri-apps/cli-linux-arm64-musl | 2.12.6 | 2.13.0 |
| node_modules/@tauri-apps/cli-linux-riscv64-gnu | 2.12.6 | 2.13.0 |
| node_modules/@tauri-apps/cli-linux-x64-gnu | 2.12.6 | 2.13.0 |
| node_modules/@tauri-apps/cli-linux-x64-musl | 2.12.6 | 2.13.0 |
| node_modules/@tauri-apps/cli-win32-arm64-msvc | 2.12.6 | 2.13.0 |
| node_modules/@tauri-apps/cli-win32-ia32-msvc | 2.12.6 | 2.13.0 |
| node_modules/@tauri-apps/cli-win32-x64-msvc | 2.12.6 | 2.13.0 |
| node_modules/@types/react | 19.3.0 | 19.3.3 |
| node_modules/napi-windows-process-start-time | — | 0.1.0 |
| node_modules/postcss | 8.5.33 | 8.5.34 |
| node_modules/rolldown | 1.2.18 | 1.3.4 |
| node_modules/source-map-js | 1.2.4 | 1.3.0 |
| node_modules/vite | 8.3.8 | 8.4.0 |

## 公式根拠

- [npm registry](https://registry.npmjs.org/)、[crates.io](https://crates.io/)、[Cargo index](https://index.crates.io/)。
- [Tauri 2.13.0と移行点](https://github.com/tauri-apps/tauri/releases/tag/tauri-v2.13.0)、[CLI 2.13.0](https://github.com/tauri-apps/tauri/releases/tag/tauri-cli-v2.13.0)、[tauri-build 2.8.0](https://github.com/tauri-apps/tauri/releases/tag/tauri-build-v2.8.0)。
- [Vite 8.4.0](https://github.com/vitejs/vite/releases/tag/v8.4.0)、[Rolldown 1.3.4](https://github.com/rolldown/rolldown/releases/tag/v1.3.4)、[Vite公式依存定義](https://registry.npmjs.org/vite/8.4.0)、[WASI binding公式定義](https://registry.npmjs.org/@rolldown/binding-wasm32-wasi/1.3.4)。
- [sha2 0.11.2](https://crates.io/crates/sha2/0.11.2)、[i_overlay 9.2.1](https://crates.io/crates/i_overlay/9.2.1)。
- [FreeType](https://freetype.org/)、[libpng](https://libpng.org/pub/png/libpng.html)、[HarfBuzz](https://github.com/harfbuzz/harfbuzz/releases/latest)、[zlib](https://github.com/madler/zlib/releases/latest)、[zlib-ng](https://github.com/zlib-ng/zlib-ng/releases/latest)、[ttfautohint](https://freetype.org/ttfautohint/)、[psautohint](https://github.com/adobe-type-tools/psautohint/releases/latest)、[FontForge](https://github.com/fontforge/fontforge/releases/latest)。

## 実測した検証

- 🟢 [Done] npm test：5件成功。
- 🟢 [Done] npm run build：TypeScript／Vite 8.4.0成功。最終メインチャンク493.04 kB、npm監査0件。
- 🟢 [Done] cargo check --workspace --all-targets --locked：成功。
- 🟢 [Done] 配布関連Pythonテスト9件、Rust整形、git diff --check成功。
- 🟢 [Done] ライセンス一覧再生成：Rust583件・npm83件、MPL未改変ソース5件。依存から消えた旧CSS parser／selectorの生成済みMPLソースアーカイブ2件を除き、必要な原文告知を再収録。
- ⭕️ [Pending] GUI操作、複数DPI、Windows/Linux実機、署名付き更新配布物・公証・実更新インストール。新Linuxのメディアplugin配布等も保留。
- 🟢 [Done] cargo test --workspace --locked：585件成功、失敗0、既存18件ignore。フォント入出力、WOFF2、CFF/CID、可変・複数マスター、カラー、ヒンティング、保存・変換の回帰を含む。
- 🟢 [Done] cargo test -p font-renderer --locked -- --ignored：実Metal GPUの17件成功。SVG／COLR、palette、縦組み、可変マスター、参照画像、穴、thumbnail等を確認。
- 🟢 [Done] 最終Cargo／npm lockのプレリリースなし、ライセンス一覧2部の一致とlockfile SHA-256一致を確認。
- 🟢 [Done] cargo clippy --workspace --all-targets --locked --no-deps -- -D warnings：成功。今回の更新で検証の失敗や追加のアプリコード修正はなかった。
