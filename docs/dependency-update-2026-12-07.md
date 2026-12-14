# 外部依存の安定版更新 — 2026-12-07

## 範囲と既存作業の保持

開始時には2026-11-30の依存更新結果（manifest／lock／ROADMAP／生成schema／ライセンス一覧・旧MPLアーカイブ削除）と未追跡の更新記録が残っていた。これらを保持し、今回の更新前ファイルを一時退避してその時点との差分を以下に記録する。HEADとの差分を今回だけの変更とは扱わない。リポジトリーと親のAGENTS.mdはなくチャットの指示を適用した。

全直接依存をcrates.io max_stable_version／npm latestと照合、間接依存を公式レジストリで更新。beta／RC／nightlyは除外。Tauri 2 + Rust Document/State/Renderer、wgpu、大容量データのRust/GPU保持、英語・日本語・简体中文を維持する。

## 障害と互換性対応

- 初回cargo update --dry-runはsha2 =0.11.2が上流でYANKEDになったため依存再解決に失敗した。既存locked buildが過去に成功していたこととは区別する。font-coreとsrc-tauriをstable 0.11.3へ置換して再解決を回復。上流CHANGELOGの取り下げ表示と、aarch64 big-endian／明示backend／RISC-V修正を確認。
- wgpu 30.0.2 → 31.0.1のメジャー更新を評価・適用。31.0.0に続く31.0.1のlock依存修正を含む。TextureDescriptorにtexture_binding_view_dimension: Noneを追加し、既存2Dテクスチャの推論を維持。native描画・thumbnailのQueue::submitのOption戻り値を検査し、未送信を成功として返さない。実GPUテストのテクスチャ記述子も新APIへ合わせた。
- wgpu 31のdefault_queue／texture view swizzleは既存Defaultを利用し、追加featureは要求しない。MetalのPostMultiplied → PreMultiplied変更に対して、既存surfaceはOpaqueであり変更不要。MapMode::Readとreadback viewの寿命を確認し、viewをpoll／unmapにまたがって保持しない構成を維持。GPUはRust native側で実行し、WebGPUのsubmit戻り値をアプリの対象としない。Lost／Outdated等のOS実機挙動はPending。
- lopdf 0.47.0 → 0.48.0。ToUnicode／CMap／filter／xref等の修正に加えObject::Realがf64へ変更。PDFパスの数値読み取りを直接f64として扱い、小数座標の精度回帰テストを追加。入力・展開量の既存上限を維持。
- Brotli 9.1.3 → 9.1.5は両利用crateの厳密指定を揃えた。allocator失敗時の返り値、辞書stream、C呼出しの不正enum検査の上流修正を確認。
- windows-sys 0.61.2 → 0.101.0。フォント登録経路で使うAddFontResourceExW／RemoveFontResourceExW／SendMessageTimeoutWと定数・ハンドルの型を公式配布ソースで比較し、同じ呼び出しが可能と確認。Windows本体のコンパイル・実機はこのmacOS環境ではPendingであり、host all-targetsをWindows検証済みとは扱わない。
- Vite 8.4.0 → 8.4.1、React plugin 6.3.0 → 6.3.1。既存UIコードや設定の追加変更は不要。Tauri 2.13.0／React 19.3.1等その他の直接依存はlatest stableを維持。

## 見送り・同梱コード

- Rolldown 1.4.0はVite 8.4.1の1.3系要求に対して強制しない。対応する1.3.4／@oxc-project/types 0.160.0を保持。nanoid 3.3.20もPostCSSの3.x制約により6.0.2へ強制しない。
- 更新後cargo update --dry-run --verboseは変更0。target-lexicon 0.13.5はcfg-exprの厳密指定による旧版を維持。
- FreeType 2.15.0、HarfBuzz 15.2.0、libpng 1.6.59（未コンパイル）、zlib 1.4／libz-sys 1.1.33、zlib-ng 2.3.3（未使用）、ttfautohint 1.8.4、psautohint 2.4.0は公式stableと一致し維持。独自vendor修正、静的リンク、原文ライセンスは保持。FontForgeの公式stableは20251009で、runtime／配布へ組み込まない。

## Cargo.lock（開始時点からの差分）

| 項目 | 更新前 | 更新後 |
| --- | --- | --- |
| android_system_properties | 0.1.6 | 0.1.7 |
| bit-set | 0.10.0, 0.11.1 | 0.11.1 |
| bit-vec | 0.10.2, 0.9.1 | 0.10.2 |
| brotli | 9.1.3 | 9.1.5 |
| brotli-decompressor | 5.0.3, 6.4.1 | 5.0.3, 6.4.2 |
| byteorder | 1.5.0 | 1.5.1 |
| cc | 1.12.0 | 1.13.0 |
| chacha20 | 0.10.2 | — |
| find-msvc-tools | 0.1.16 | 0.1.17 |
| glow | 0.17.0 | 0.18.0 |
| http | 1.5.0 | 1.6.0 |
| image-webp | 0.2.4 | 0.2.5 |
| javascriptcore-rs | 2.0.0 | 2.1.0 |
| javascriptcore-rs-sys | 2.0.0 | 2.1.0 |
| jiff | 0.2.46, 1.0.3 | 0.2.46, 1.1.0 |
| jiff-core | 0.1.8, 1.0.2 | 0.1.8, 1.1.0 |
| jiff-static | 0.2.46, 1.0.3 | 0.2.46, 1.1.0 |
| lopdf | 0.47.0 | 0.48.0 |
| macro_rules_attribute | — | 0.2.3 |
| macro_rules_attribute-proc_macro | — | 0.2.3 |
| memchr | 2.8.3 | 2.8.4 |
| muda | 0.22.0 | 0.22.2 |
| naga | 30.0.2 | 31.0.1 |
| naga-types | 30.0.2 | 31.0.1 |
| pastey | — | 0.2.3 |
| pin-project-lite | 0.2.18 | 0.2.19 |
| rand | 0.10.4 | — |
| rand_core | 0.10.1 | — |
| rustc-hash | 1.1.0, 2.1.3 | 1.1.0, 2.1.4 |
| rustls | 0.23.46 | 0.23.48 |
| serde_json | 1.0.154 | 1.0.156 |
| sha2 | 0.11.2 | 0.11.3 |
| sync_wrapper | 1.0.2 | 1.0.3 |
| webkit2gtk | 3.0.0 | 3.1.0 |
| webkit2gtk-sys | 3.0.0 | 3.1.0 |
| wgpu | 30.0.2 | 31.0.1 |
| wgpu-core | 30.0.2 | 31.0.1 |
| wgpu-core-deps-apple | 30.0.2 | 31.0.1 |
| wgpu-core-deps-emscripten | 30.0.2 | 31.0.1 |
| wgpu-core-deps-linux-android-bsd | — | 31.0.1 |
| wgpu-core-deps-windows | — | 31.0.1 |
| wgpu-core-deps-windows-linux-android | 30.0.2 | — |
| wgpu-hal | 30.0.2 | 31.0.1 |
| wgpu-naga-bridge | 30.0.2 | 31.0.1 |
| wgpu-sync | — | 31.0.1 |
| wgpu-types | 30.0.2 | 31.0.1 |
| windows-link | 0.2.1 | 0.101.0, 0.2.1 |
| windows-sys | 0.45.0, 0.52.0, 0.61.2 | 0.101.0, 0.45.0, 0.52.0, 0.61.2 |

## npm lock（開始時点からの差分）

| 項目 | 更新前 | 更新後 |
| --- | --- | --- |
| node_modules/@rolldown/pluginutils | 1.0.1 | 1.1.1 |
| node_modules/@vitejs/plugin-react | 6.3.0 | 6.3.1 |
| node_modules/vite | 8.4.0 | 8.4.1 |

## 公式根拠

- [crates.io](https://crates.io/)、[Cargo index](https://index.crates.io/)、[npm registry](https://registry.npmjs.org/)。
- [sha2 0.11.3](https://crates.io/crates/sha2/0.11.3)と配布CHANGELOG、[wgpu 31移行変更履歴](https://github.com/gfx-rs/wgpu/blob/v31.0.1/CHANGELOG.md)、[wgpu 31.0.1](https://github.com/gfx-rs/wgpu/releases/tag/v31.0.1)。
- [lopdf 0.48](https://github.com/J-F-Liu/lopdf/releases/tag/v0.48.0)、[Brotli 9.1.5](https://crates.io/crates/brotli/9.1.5)と配布README、[windows-sys 0.101.0](https://crates.io/crates/windows-sys/0.101.0)の生成API定義。windows-rsの同名GitHub release URLは404だったため、版の確認と比較は公式crateを用いた。
- [Vite 8.4.1](https://github.com/vitejs/vite/releases/tag/v8.4.1)、[React plugin 6.3.1](https://github.com/vitejs/vite-plugin-react/releases/tag/plugin-react%406.3.1)。
- [FreeType](https://freetype.org/)、[libpng](https://libpng.org/pub/png/libpng.html)、[HarfBuzz](https://github.com/harfbuzz/harfbuzz/releases/latest)、[zlib](https://github.com/madler/zlib/releases/latest)、[zlib-ng](https://github.com/zlib-ng/zlib-ng/releases/latest)、[ttfautohint](https://freetype.org/ttfautohint/)、[psautohint](https://github.com/adobe-type-tools/psautohint/releases/latest)、[FontForge](https://github.com/fontforge/fontforge/releases/latest)。

## 検証

- 🟢 [Done] npm test：5件成功。npm run build：TypeScript／Vite 8.4.1成功、npm監査0件。
- 🟢 [Done] cargo check --workspace --all-targets --locked：wgpu互換性調整後に成功。
- 🟢 [Done] 配布関連Pythonテスト9件成功。ライセンス一覧をRust585件・npm83件、MPL未改変ソース5件へ再生成。
- ⭕️ [Pending] Windows/Linuxのコンパイル・実機、GUI操作・複数DPI、surface Lost／Outdated、署名付き更新配布物・公証・実更新インストール。
- 🟢 [Done] cargo test --workspace --locked：586件成功、失敗0、既存18件ignore。追加したPDF小数座標精度テスト、フォント入出力・WOFF2・CFF/CID・可変・複数マスター・カラー・ヒント・保存／変換を含む。
- 🟢 [Done] ライセンス一覧2部と最終lockfile SHA-256一致、最終Cargo／npm lockにプレリリースがないことを確認。
- 🟢 [Done] cargo test -p font-renderer --locked -- --ignored：wgpu 31.0.1／実Metal GPUの17件成功。SVG／COLR、palette、縦組み、可変マスター、components、参照画像、穴、thumbnail等を確認。
- 🟢 [Done] cargo clippy --workspace --all-targets --locked --no-deps -- -D warnings：成功。Rust整形とgit diff --checkも成功。
