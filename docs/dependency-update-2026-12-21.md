# 外部依存の安定版更新 — 2026-12-21

12月14日の検証済みブランチを基点とし、開始時に未追跡だったAGENTS.mdは保持しコミット対象外とした。全直接依存は公式npm latestとcrates.io max_stable_version、間接依存は両レジストリの解決結果で確認。Tauri 2、Rust Document/State/Renderer、wgpu、三言語の構成を維持した。

- TypeScript 7.1.2、Vite 8.4.4、React型定義19.3.4を適用。ViteのRolldown要求が~1.5.0となり、前回見送った1.5系を1.5.1で採用。型検査と本番UIビルドで互換性を確認した。
- Brotli 9.1.6は両利用crateの厳密指定を揃えた。配布READMEのエンコーダ性能・空ストリーム処理修正を確認。i_overlay 9.4.0はバッファ再利用・粗い座標丸めの修正を含み、既存輪郭演算APIを維持した。
- FreeType 2.15.0、HarfBuzz 15.2.0、libpng 1.6.59（未コンパイル）、zlib 1.4、zlib-ng 2.3.3（未使用）、ttfautohint 1.8.4、psautohint 2.4.0は公式stableを維持し、vendor独自修正・原文告知を保持。FontForgeの公式stableは20251009で実行・配布へ追加しない。
- target-lexicon 0.13.5はcfg-exprの厳密指定を維持。nanoid 6.0.2はPostCSSの3.x要求に対して強制しない。Cargoの再解決で追加更新0件。

公式根拠：[npm](https://registry.npmjs.org/)、[crates.io](https://crates.io/)、[TypeScript 7.1.2](https://github.com/microsoft/TypeScript/releases/tag/v7.1.2)、[Vite 8.4.4](https://github.com/vitejs/vite/releases/tag/v8.4.4)、[Rolldown 1.5.1](https://github.com/rolldown/rolldown/releases/tag/v1.5.1)、[Brotli](https://crates.io/crates/brotli/9.1.6)、[i_overlay](https://crates.io/crates/i_overlay/9.4.0)と公式配布の変更履歴、[FreeType](https://freetype.org/)、[HarfBuzz](https://github.com/harfbuzz/harfbuzz/releases/latest)、[libpng](https://libpng.org/pub/png/libpng.html)、[zlib](https://github.com/madler/zlib/releases/latest)、[zlib-ng](https://github.com/zlib-ng/zlib-ng/releases/latest)、[ttfautohint](https://freetype.org/ttfautohint/index.html)、[psautohint](https://github.com/adobe-type-tools/psautohint/releases/latest)、[FontForge](https://github.com/fontforge/fontforge/releases/latest)。

## Cargo.lockの差分

| 項目 | 更新前 | 更新後 |
| --- | --- | --- |
| autocfg | 1.5.1 | 1.5.2 |
| block-buffer | 0.12.2 | 0.12.3 |
| brotli | 9.1.5 | 9.1.6 |
| cc | 1.14.0 | 1.15.0 |
| ctor | 1.0.14 | 1.0.15 |
| dom_query | 0.30.0 | 0.30.1 |
| erased-serde | 0.4.11 | 0.4.12 |
| field-offset | 0.3.6 | 0.3.7 |
| hyper-rustls | 0.27.10 | 0.27.11 |
| i_overlay | 9.3.0 | 9.4.0 |
| jni | 0.21.1, 0.22.4 | 0.21.1, 0.22.5 |
| jni-macros | 0.22.4 | 0.22.5 |
| kurbo | 0.13.1 | 0.13.2 |
| libc | 0.2.191 | 0.2.192 |
| link-section | 0.19.4 | 0.19.5 |
| muda | 0.22.2 | 0.22.3 |
| plist | 1.10.5 | 1.11.0 |
| pxfm | 0.2.1 | 0.2.2 |
| rangemap | 1.9.0 | 1.10.0 |
| rustc-hash | 1.1.0, 2.1.4 | 1.1.0, 2.1.5 |
| smallvec | 1.16.6 | 1.16.7 |
| tar | 0.4.46 | 0.4.47 |
| tokio | 1.54.2 | 1.55.0 |
| toml_edit | 0.25.21+spec-1.1.0 | 0.25.22+spec-1.1.0 |
| tracing | 0.1.44 | 0.1.45 |
| version-compare | 0.2.1 | 0.2.2 |
| windows-link | 0.101.0, 0.2.1 | 0.100.0, 0.101.0, 0.2.1 |
| zip | 9.9.0 | 9.10.0 |
| zlib-rs | 0.6.9 | 0.6.10 |
| zune-core | 0.5.4 | 0.5.5 |
| zune-jpeg | 0.5.15 | 0.5.17 |

## package-lock.jsonの差分

| 項目 | 更新前 | 更新後 |
| --- | --- | --- |
| node_modules/@oxc-project/types | 0.161.0 | 0.163.0 |
| node_modules/@rolldown/binding-android-arm-eabi | 1.4.0 | 1.5.1 |
| node_modules/@rolldown/binding-android-arm64 | 1.4.0 | 1.5.1 |
| node_modules/@rolldown/binding-darwin-arm64 | 1.4.0 | 1.5.1 |
| node_modules/@rolldown/binding-darwin-x64 | 1.4.0 | 1.5.1 |
| node_modules/@rolldown/binding-freebsd-x64 | 1.4.0 | 1.5.1 |
| node_modules/@rolldown/binding-linux-arm-gnueabihf | 1.4.0 | 1.5.1 |
| node_modules/@rolldown/binding-linux-arm64-gnu | 1.4.0 | 1.5.1 |
| node_modules/@rolldown/binding-linux-arm64-musl | 1.4.0 | 1.5.1 |
| node_modules/@rolldown/binding-linux-ppc64-gnu | 1.4.0 | 1.5.1 |
| node_modules/@rolldown/binding-linux-s390x-gnu | 1.4.0 | 1.5.1 |
| node_modules/@rolldown/binding-linux-x64-gnu | 1.4.0 | 1.5.1 |
| node_modules/@rolldown/binding-linux-x64-musl | 1.4.0 | 1.5.1 |
| node_modules/@rolldown/binding-openharmony-arm64 | 1.4.0 | 1.5.1 |
| node_modules/@rolldown/binding-wasm32-wasi | 1.4.0 | 1.5.1 |
| node_modules/@rolldown/binding-win32-arm64-msvc | 1.4.0 | 1.5.1 |
| node_modules/@rolldown/binding-win32-x64-msvc | 1.4.0 | 1.5.1 |
| node_modules/@types/react | 19.3.3 | 19.3.4 |
| node_modules/@typescript/typescript-aix-ppc64 | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-android-arm64 | — | 7.1.2 |
| node_modules/@typescript/typescript-darwin-arm64 | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-darwin-x64 | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-freebsd-arm64 | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-freebsd-x64 | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-linux-arm | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-linux-arm64 | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-linux-loong64 | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-linux-mips64el | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-linux-ppc64 | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-linux-riscv64 | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-linux-s390x | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-linux-x64 | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-netbsd-arm64 | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-netbsd-x64 | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-openbsd-arm64 | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-openbsd-x64 | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-sunos-x64 | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-win32-arm64 | 7.0.2 | 7.1.2 |
| node_modules/@typescript/typescript-win32-x64 | 7.0.2 | 7.1.2 |
| node_modules/rolldown | 1.4.0 | 1.5.1 |
| node_modules/typescript | 7.0.2 | 7.1.2 |
| node_modules/vite | 8.4.2 | 8.4.4 |

## 検証

- 🟢 [Done] npm test 5件、npm run build成功。メインチャンク487.57 kB。
- 🟢 [Done] 配布関連Pythonテスト9件成功。Rust572件・npm84件・MPL未改変ソース5件。ライセンス一覧2部とlockfile SHA-256の一致、およびプレリリースなしを確認。
- ⭕️ [Pending] Windows/Linux実機、GUI操作と複数DPI、署名付き更新配布物・公証。

- 🟢 [Done] `cargo check --workspace --all-targets --locked`：成功。
- 🟢 [Done] `cargo test --workspace --locked`：586件成功、失敗0件、通常除外18件。フォント入出力、輪郭、CFF、可変・カラーの回帰を含む。
- 🟢 [Done] `cargo test -p font-renderer --locked -- --ignored`：17件成功、失敗0件、通常除外0件。実Metal GPUで描画を確認。
