# 外部依存の安定版更新 — 2026-12-14

## 対象・既存作業・Git規約

開始時は2026-11-30／12-07の未コミットの依存更新、wgpu互換性・PDF精度の調整、生成schema・ライセンス、更新記録が残っていた。変更を巻き戻さず保持し、開始時点のmanifest／lockを一時退避して今回の差分を以下に記録する。これらの関連する依存更新も最終構成として再検証し、今回の専用branch codex/fonts-stable-2026-12-14にまとめてcommit／pushする。今回追加されたAGENTS.md自体は変更・commitしない。GitHub mainへのmergeは行わない。

リポジトリーのAGENTS.md（Git workflow）とチャットの指示を適用。全直接依存をcrates.io max_stable_version／npm latestで確認し、間接依存を公式index／レジストリで更新した。beta・RC・nightlyは除外。Tauri 2 + Rust Document/State/Renderer、wgpu、大容量データのRust/GPU保持、英語・日本語・简体中文を維持する。

## 更新と互換性

- Tauri 2.13.0 → 2.13.1、tauri-build 2.8.0 → 2.8.1、CLI 2.13.0 → 2.13.1。focused window取得時のdeadlock、tray cleanup、Windows多数command登録時のrelease stack overflow／MSI等の修正を確認。runtime-wryは上流要求に従い2.14.0へ。既存のmenu／command／windowのアプリ側API変更は不要。
- resvg/usvg 0.50.0 → 0.51.0。画像・font resolverがOptionsからResolversへ移り、Tree::from_strに第3引数が必要となったため、初回cargo checkは4件のAPIコンパイルエラーで失敗。アプリのSVG処理を新しいResolversとcallback引数へ移行して解決。データURLは正規化PNGのみ、通常URLは常にNoneを返し、外部ファイル読み込み拒否を維持。text・system-font探索は無効。新フィルター処理filtraとlinearRGB対応が上流へ追加されても、アプリの既存SVG subset・filter拒否・sRGB／メモリー上限を拡張しない。MSRV 1.89に対しRust 1.99.1で検証。
- i_overlay 9.2.1 → 9.3.0、roxmltree 0.21.2 → 0.21.3、minisign-verify 0.3.0 → 0.3.2。既存輪郭演算・XML・署名検証APIを維持。serde／serde_json／unicode-segmentation／cc／tokio等も互換範囲の最新版へ。
- Vite 8.4.1 → 8.4.2とPostCSS 8.5.34 → 8.5.35。Vite 8.4.2の~1.4.0要求に従いRolldown 1.3.4 → 1.4.0、対応bindingと@oxc-project/types 0.161.0へ。overrideは追加しない。既存UI設定の修正は不要。
- 旧版を含む不要なchrono／jiff／schemars等は上流依存解決で外れた。ライセンス生成対象は今回の最終lockに合わせる。

## 見送り・ネイティブ

- cargo update --dry-run --verboseの最終結果は更新0件。target-lexicon 0.13.5はcfg-exprの厳密指定で維持。Rolldown 1.5.0はViteの1.4系列要求に対し強制せず、@oxc-project/typesも対応版を保持。nanoid 3.3.20はPostCSSの3.x制約により6.0.2へ強制しない。
- FreeType 2.15.0、HarfBuzz 15.2.0、libpng 1.6.59（未コンパイル）、zlib 1.4／libz-sys 1.1.33、zlib-ng 2.3.3（未使用）、ttfautohint 1.8.4、psautohint 2.4.0はstableを維持。独自vendor修正・静的リンク・原文告知を保持。FontForgeの公式stableは20251009で実行／配布に追加しない。
- ttfautohintの直接HTTP確認は403だったため、古いSourceForge mirrorを最新版の根拠にはせず、公式indexの検索結果と公式SourceForge配布一覧で1.8.4を照合した。

## Cargo.lock（開始時点との差分）

| 項目 | 更新前 | 更新後 |
| --- | --- | --- |
| block-buffer | 0.12.1 | 0.12.2 |
| bs58 | 0.5.1 | — |
| cc | 1.13.0 | 1.14.0 |
| chrono | 0.4.45 | — |
| combine | 4.6.9 | 4.6.10 |
| cookie | 0.18.3 | 0.18.4 |
| core-foundation | 0.10.1, 0.9.4 | 0.10.1 |
| cpufeatures | 0.3.1 | 0.3.2 |
| fearless_simd | — | 1.3.0 |
| filtra | — | 0.1.1 |
| filtra_core | — | 0.1.1 |
| filtra_kernels | — | 0.1.1 |
| filtra_types | — | 0.1.1 |
| find-msvc-tools | 0.1.17 | 0.1.18 |
| getrandom | 0.2.17, 0.3.4, 0.4.3 | 0.2.17, 0.3.4, 0.4.4 |
| hex | 0.4.3 | — |
| hybrid-array | 0.4.15 | 0.4.16 |
| hyper | 1.13.0 | 1.13.1 |
| hyper-util | 0.1.21 | 0.1.22 |
| i_overlay | 9.2.1 | 9.3.0 |
| iana-time-zone | 0.1.65 | — |
| iana-time-zone-haiku | 0.1.2 | — |
| indexmap | 1.9.3, 2.14.2 | 1.9.3, 2.15.0 |
| jiff | 0.2.46, 1.1.0 | — |
| jiff-core | 0.1.8, 1.1.0 | — |
| jiff-static | 0.2.46, 1.1.0 | — |
| jiff-tzdb | 0.1.10, 1.0.0 | — |
| jiff-tzdb-platform | 0.1.3, 1.0.0 | — |
| minisign-verify | 0.3.0 | 0.3.2 |
| mio | 1.2.5 | 1.2.6 |
| moxcms | 0.8.1 | 0.8.2 |
| pxfm | 0.1.30 | 0.2.1 |
| r-efi | 5.3.0, 6.0.0 | 5.3.0, 7.2.0 |
| ref-cast | 1.0.27 | — |
| ref-cast-impl | 1.0.27 | — |
| resvg | 0.50.0 | 0.51.0 |
| roxmltree | 0.21.2 | 0.21.3 |
| rustls | 0.23.48 | 0.23.49 |
| schannel | 0.1.30 | 0.1.31 |
| schemars | 0.8.22, 0.9.0, 1.2.3 | 0.8.22 |
| serde | 1.0.229 | 1.0.230 |
| serde_core | 1.0.229 | 1.0.230 |
| serde_derive | 1.0.229 | 1.0.230 |
| serde_json | 1.0.156 | 1.0.157 |
| simd_cesu8 | 1.2.0 | 1.2.1 |
| siphasher | 1.0.4 | 1.0.5 |
| socket2 | 0.6.5 | 0.6.7 |
| softbuffer | 0.4.8 | — |
| system-configuration | 0.7.0 | 0.8.0 |
| tauri | 2.13.0 | 2.13.1 |
| tauri-build | 2.8.0 | 2.8.1 |
| tauri-codegen | 2.8.0 | 2.8.1 |
| tauri-macros | 2.8.0 | 2.8.1 |
| tauri-plugin | 2.8.0 | 2.8.1 |
| tauri-runtime | 2.13.0 | 2.13.1 |
| tauri-runtime-wry | 2.13.0 | 2.14.0 |
| tauri-utils | 2.11.0 | 2.11.1 |
| tokio | 1.54.1 | 1.54.2 |
| tracing-core | 0.1.36 | 0.1.37 |
| unicode-segmentation | 1.13.3 | 1.14.0 |
| usvg | 0.50.0 | 0.51.0 |
| windows-registry | 0.6.1 | 0.101.0 |
| windows-result | 0.4.1 | 0.101.0, 0.4.1 |
| windows-strings | 0.5.1 | 0.101.0, 0.5.1 |

## npm lock（開始時点との差分）

| 項目 | 更新前 | 更新後 |
| --- | --- | --- |
| node_modules/@oxc-project/types | 0.160.0 | 0.161.0 |
| node_modules/@rolldown/binding-android-arm-eabi | 1.3.4 | 1.4.0 |
| node_modules/@rolldown/binding-android-arm64 | 1.3.4 | 1.4.0 |
| node_modules/@rolldown/binding-darwin-arm64 | 1.3.4 | 1.4.0 |
| node_modules/@rolldown/binding-darwin-x64 | 1.3.4 | 1.4.0 |
| node_modules/@rolldown/binding-freebsd-x64 | 1.3.4 | 1.4.0 |
| node_modules/@rolldown/binding-linux-arm-gnueabihf | 1.3.4 | 1.4.0 |
| node_modules/@rolldown/binding-linux-arm64-gnu | 1.3.4 | 1.4.0 |
| node_modules/@rolldown/binding-linux-arm64-musl | 1.3.4 | 1.4.0 |
| node_modules/@rolldown/binding-linux-ppc64-gnu | 1.3.4 | 1.4.0 |
| node_modules/@rolldown/binding-linux-s390x-gnu | 1.3.4 | 1.4.0 |
| node_modules/@rolldown/binding-linux-x64-gnu | 1.3.4 | 1.4.0 |
| node_modules/@rolldown/binding-linux-x64-musl | 1.3.4 | 1.4.0 |
| node_modules/@rolldown/binding-openharmony-arm64 | 1.3.4 | 1.4.0 |
| node_modules/@rolldown/binding-wasm32-wasi | 1.3.4 | 1.4.0 |
| node_modules/@rolldown/binding-win32-arm64-msvc | 1.3.4 | 1.4.0 |
| node_modules/@rolldown/binding-win32-x64-msvc | 1.3.4 | 1.4.0 |
| node_modules/@tauri-apps/cli | 2.13.0 | 2.13.1 |
| node_modules/@tauri-apps/cli-darwin-arm64 | 2.13.0 | 2.13.1 |
| node_modules/@tauri-apps/cli-darwin-x64 | 2.13.0 | 2.13.1 |
| node_modules/@tauri-apps/cli-linux-arm-gnueabihf | 2.13.0 | 2.13.1 |
| node_modules/@tauri-apps/cli-linux-arm64-gnu | 2.13.0 | 2.13.1 |
| node_modules/@tauri-apps/cli-linux-arm64-musl | 2.13.0 | 2.13.1 |
| node_modules/@tauri-apps/cli-linux-riscv64-gnu | 2.13.0 | 2.13.1 |
| node_modules/@tauri-apps/cli-linux-x64-gnu | 2.13.0 | 2.13.1 |
| node_modules/@tauri-apps/cli-linux-x64-musl | 2.13.0 | 2.13.1 |
| node_modules/@tauri-apps/cli-win32-arm64-msvc | 2.13.0 | 2.13.1 |
| node_modules/@tauri-apps/cli-win32-ia32-msvc | 2.13.0 | 2.13.1 |
| node_modules/@tauri-apps/cli-win32-x64-msvc | 2.13.0 | 2.13.1 |
| node_modules/postcss | 8.5.34 | 8.5.35 |
| node_modules/rolldown | 1.3.4 | 1.4.0 |
| node_modules/vite | 8.4.1 | 8.4.2 |

## 公式根拠

- [crates.io](https://crates.io/)、[Cargo index](https://index.crates.io/)、[npm registry](https://registry.npmjs.org/)。
- [Tauri 2.13.1](https://github.com/tauri-apps/tauri/releases/tag/tauri-v2.13.1)、[CLI 2.13.1](https://github.com/tauri-apps/tauri/releases/tag/tauri-cli-v2.13.1)、[resvg 0.51変更履歴](https://github.com/linebender/resvg/blob/v0.51.0/CHANGELOG.md)、[Vite 8.4.2](https://github.com/vitejs/vite/releases/tag/v8.4.2)。
- [i_overlay 9.3.0](https://crates.io/crates/i_overlay/9.3.0)、[roxmltree 0.21.3](https://crates.io/crates/roxmltree/0.21.3)、[minisign-verify 0.3.2](https://crates.io/crates/minisign-verify/0.3.2)。
- [FreeType](https://freetype.org/)、[libpng](https://libpng.org/pub/png/libpng.html)、[HarfBuzz](https://github.com/harfbuzz/harfbuzz/releases/latest)、[zlib](https://github.com/madler/zlib/releases/latest)、[zlib-ng](https://github.com/zlib-ng/zlib-ng/releases/latest)、[ttfautohint公式index](https://freetype.org/ttfautohint/index.html)・[公式配布一覧](https://sourceforge.net/projects/freetype/files/ttfautohint/)、[psautohint](https://github.com/adobe-type-tools/psautohint/releases/latest)、[FontForge](https://github.com/fontforge/fontforge/releases/latest)。

## 実測した検証

- 🟢 [Done] npm test：5件成功。npm run build：TypeScript／Vite 8.4.2成功、メインチャンク493.02 kB。npm監査0件。
- 🟢 [Done] cargo check --workspace --all-targets --locked：resvg互換性調整後に成功。
- 🟢 [Done] 配布関連Pythonテスト9件成功。ライセンス一覧はRust571件・npm83件、MPL未改変ソース5件へ更新。既存vendorの原文著作権・ライセンスを保持。
- ⭕️ [Pending] Windows/Linux実機、GUI操作、複数DPI、surface Lost／Outdated等のOS起因の描画復旧、署名付き配布物・公証・実更新インストール。host all-targetsを他OS検証済みとは扱わない。

- 🟢 [Done] cargo test --workspace --locked：586件成功、失敗0、既存18件ignore。フォント入出力、CFF／WOFF2、可変・複数マスター、カラー／SVG、PDF精度、ヒンティング、保存・変換を含む。
- 🟢 [Done] cargo test -p font-renderer --locked -- --ignored：実Metal GPUの17件成功。SVG／COLR、palette、縦組み、可変マスター、参照画像、穴、thumbnail等を確認。
- 🟢 [Done] 最終Cargo／npm lockのプレリリースなし、配布用／docs用ライセンス一覧の同一性とlockfile SHA-256一致を確認。AGENTS.mdは開始時とバイト一致。
- 🟢 [Done] cargo clippy --workspace --all-targets --locked --no-deps -- -D warnings：成功。Rust整形・git diff --checkも成功。
