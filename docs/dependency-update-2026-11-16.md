# 外部依存の安定版更新 — 2026-11-16

親を含め適用対象のリポジトリー内AGENTS.mdは見つからず、チャットの指示を適用。開始時にフォント出力・命名・画面と docs/mcp の未コミット作業があったため、これらを保持した。公式npm・crates.io max_stable_version・Cargo indexで安定版を照合。Tauri 2、Rust Document/State/Renderer、wgpu、三言語の構成は維持した。

## 互換性と見送り

- Brotliは9.1.3へ。9.1.2の辞書境界でのpanic修正を含む。font-coreとfont-hinting-nativeの厳密指定が初回解決で衝突したため両方を揃えた。
- resvg/usvg 0.50では空要素の境界がOptionになり、解析の最大深さが設定可能になった。既存の使用箇所と画像制限は変更不要。wgpuとNaga等を30.0.2へ揃え、Metal上の描画を検証する。i_overlay・UUIDも安定版へ。
- libz-sys 1.1.33の上流パッケージはzlib 1.4を収録。既存vendorと比較し、共通ソース・build.rs・FFI・ライセンスが一致したため、上流の変更済みmanifestと付属lockを反映。既存の完全な公式zlib 1.4ソースと静的リンク設定は保持。
- Reactプラグイン6.3.0はBabel並列presetの変更を含む。アプリのVite設定に変更不要。PostCSS 8.5.33を適用。
- Rolldown 1.3.2はVite 8.3.6の1.2系要求により見送り。互換範囲の1.2.19は新規WASI binding経由で@emnapiのbetaを含むため除外し、1.2.18へ。1.2.17はnpm未配布。1.2.18に揃う全OS bindingを更新し、1.2系の@oxc-project/types 0.156.0を維持。PostCSSのnanoid 3.x制約も維持し6.xを強制しない。
- Cargoのgeneric-array 0.14.7、toml 0.8.2、toml_datetime 0.6.3、toml_edit 0.20.2は上流制約を維持。
- FreeType 2.15.0、HarfBuzz 15.1.0、未コンパイルlibpng 1.6.59、zlib 1.4、ttfautohint 1.8.4、psautohint 2.4.0は変更なし。FontForge公式stableは20251009。実行・配布依存には追加しない。FreeTypeの独自MVAR修正を含む既存vendorを保持。

## Cargo.lock

| 項目 | 更新前 | 更新後 |
| --- | --- | --- |
| bit-set | 0.10.0, 0.8.0 | 0.10.0, 0.11.1, 0.8.0 |
| bit-vec | 0.8.0, 0.9.1 | 0.10.2, 0.8.0, 0.9.1 |
| brotli | 9.1.1 | 9.1.3 |
| brotli-decompressor | 5.0.3, 6.3.0 | 5.0.3, 6.3.2 |
| bumpalo | 3.20.3 | 3.20.4 |
| cc | 1.11.1 | 1.11.2 |
| const-oid | 0.10.2 | 0.10.3 |
| crc32fast | 1.5.4 | 1.5.5 |
| cssparser | 0.37.0 | 0.37.0, 0.38.0 |
| ctor | 1.0.13 | 1.0.14 |
| dom_query | 0.28.0 | 0.28.0, 0.29.0 |
| errno | 0.3.14 | 0.3.15 |
| html5ever | 0.39.0 | 0.39.0, 0.40.1 |
| i_overlay | 9.1.0 | 9.2.0 |
| itoa | 1.0.18 | 1.0.19 |
| jiff | 0.2.41 | 0.2.46 |
| jiff-core | 0.1.4 | 0.1.8 |
| jiff-static | 0.2.41 | 0.2.46 |
| jiff-tzdb | 0.1.9 | 0.1.10 |
| libz-sys | 1.1.32 | 1.1.33 |
| link-section | — | 0.19.4 |
| markup5ever | 0.39.0 | 0.39.0, 0.40.0 |
| mio | 1.2.4 | 1.2.5 |
| naga | 30.0.1 | 30.0.2 |
| naga-types | 30.0.1 | 30.0.2 |
| nix | 0.31.3 | 0.32.0 |
| phf | 0.13.1 | 0.13.1, 0.14.0 |
| phf_codegen | 0.13.1 | 0.13.1, 0.14.0 |
| phf_generator | 0.13.1 | 0.13.1, 0.14.0 |
| phf_macros | 0.13.1 | 0.13.1, 0.14.0 |
| phf_shared | 0.13.1 | 0.13.1, 0.14.0 |
| rand | 0.10.3 | 0.10.4 |
| resvg | 0.49.0 | 0.50.0 |
| rustls-pki-types | 1.15.1 | 1.16.0 |
| rustls-webpki | 0.103.16 | 0.103.17 |
| selectors | 0.38.0 | 0.38.0, 0.41.0 |
| servo_arc | 0.4.3 | 0.4.3, 0.5.0 |
| string_cache | 0.9.0 | 0.11.0, 0.9.0 |
| string_cache_codegen | 0.6.1 | 0.11.2, 0.6.1 |
| syn | 1.0.109, 2.0.119, 3.0.9 | 1.0.109, 2.0.119, 3.0.10 |
| usvg | 0.49.0 | 0.50.0 |
| uuid | 1.29.1 | 1.29.2 |
| web_atoms | 0.2.6 | 0.2.6, 0.3.0 |
| webpki-root-certs | 1.0.11 | 1.0.12 |
| wgpu | 30.0.1 | 30.0.2 |
| wgpu-core | 30.0.1 | 30.0.2 |
| wgpu-core-deps-apple | 30.0.1 | 30.0.2 |
| wgpu-core-deps-emscripten | 30.0.1 | 30.0.2 |
| wgpu-core-deps-windows-linux-android | 30.0.1 | 30.0.2 |
| wgpu-hal | 30.0.1 | 30.0.2 |
| wgpu-naga-bridge | 30.0.1 | 30.0.2 |
| wgpu-types | 30.0.1 | 30.0.2 |
| wry | 0.57.1 | 0.57.2 |
| zip | 9.5.0 | 9.6.0 |

## package-lock.json

| 項目 | 更新前 | 更新後 |
| --- | --- | --- |
| node_modules/@rolldown/binding-android-arm-eabi | 1.2.16 | 1.2.18 |
| node_modules/@rolldown/binding-android-arm64 | 1.2.16 | 1.2.18 |
| node_modules/@rolldown/binding-darwin-arm64 | 1.2.16 | 1.2.18 |
| node_modules/@rolldown/binding-darwin-x64 | 1.2.16 | 1.2.18 |
| node_modules/@rolldown/binding-freebsd-x64 | 1.2.16 | 1.2.18 |
| node_modules/@rolldown/binding-linux-arm-gnueabihf | 1.2.16 | 1.2.18 |
| node_modules/@rolldown/binding-linux-arm64-gnu | 1.2.16 | 1.2.18 |
| node_modules/@rolldown/binding-linux-arm64-musl | 1.2.16 | 1.2.18 |
| node_modules/@rolldown/binding-linux-ppc64-gnu | 1.2.16 | 1.2.18 |
| node_modules/@rolldown/binding-linux-s390x-gnu | 1.2.16 | 1.2.18 |
| node_modules/@rolldown/binding-linux-x64-gnu | 1.2.16 | 1.2.18 |
| node_modules/@rolldown/binding-linux-x64-musl | 1.2.16 | 1.2.18 |
| node_modules/@rolldown/binding-openharmony-arm64 | 1.2.16 | 1.2.18 |
| node_modules/@rolldown/binding-win32-arm64-msvc | 1.2.16 | 1.2.18 |
| node_modules/@rolldown/binding-win32-x64-msvc | 1.2.16 | 1.2.18 |
| node_modules/@vitejs/plugin-react | 6.2.1 | 6.3.0 |
| node_modules/postcss | 8.5.32 | 8.5.33 |
| node_modules/rolldown | 1.2.16 | 1.2.18 |

## 公式根拠

- [npm registry](https://registry.npmjs.org/)、[crates.io](https://crates.io/)、[Cargo index](https://index.crates.io/)。
- [resvg 0.50変更履歴](https://github.com/linebender/resvg/blob/v0.50.0/CHANGELOG.md)、[wgpu 30.0.2変更履歴](https://github.com/gfx-rs/wgpu/blob/v30.0.2/CHANGELOG.md)、[Brotli 9.1.3](https://crates.io/crates/brotli/9.1.3)、[libz-sys 1.1.33](https://crates.io/crates/libz-sys/1.1.33)。
- [Reactプラグイン変更履歴](https://github.com/vitejs/vite-plugin-react/blob/plugin-react%406.3.0/packages/plugin-react/CHANGELOG.md)、[Rolldown 1.2.18](https://github.com/rolldown/rolldown/releases/tag/v1.2.18)、[RolldownのVite互換性注意](https://github.com/rolldown/rolldown/releases/tag/v1.3.0)。
- [FreeType](https://freetype.org/)、[HarfBuzz](https://github.com/harfbuzz/harfbuzz/releases/latest)、[zlib](https://zlib.net/)、[libpng](https://libpng.org/pub/png/libpng.html)、[ttfautohint](https://freetype.org/ttfautohint/)、[psautohint](https://github.com/adobe-type-tools/psautohint/releases/latest)、[FontForge](https://github.com/fontforge/fontforge/releases/latest)。

## 実測した検証

- 🟢 [Done] `npm run build`：TypeScript／Vite成功。メインチャンク506.84 kBについてサイズ警告あり。npm監査0件。
- 🟢 [Done] `cargo check --workspace --all-targets --locked`：最終lockで成功。
- 🟢 [Done] `cargo test --workspace --locked`：579件成功、失敗0、既存18件ignore。フォント入出力、WOFF2、CFF、可変・カラー、ヒンティング、FreeTypeの実リンクzlib 1.4とgzipフォント描画を含む。
- 🟢 [Done] `cargo test -p font-renderer --locked -- --ignored`：実Metal GPUの17件成功。
- 🟢 [Done] 配布関連Pythonテスト9件成功。Rust607件・npm81件のライセンス一覧とMPLの未改変ソース7件を更新し、一覧2部とlockfileハッシュの一致を確認。Rolldown試行中は新規WASI系依存の0BSD宣言でライセンス生成が停止したが、betaを含まない版を採用した最終構成では成功。
- 🟢 [Done] `git diff --check`：成功。
- ⭕️ [Pending] Windows/Linuxの実機、GUI操作、署名付き配布物・公証。macOS上の全ターゲット検査は他OS実行を含まない。
