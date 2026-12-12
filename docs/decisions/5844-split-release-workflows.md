## #5844 - Split release.yml into per-artifact build workflows

**What was decided.**
- Split `.github/workflows/release.yml` into eight per-artifact workflows (`build-linux.yml`, `build-macos.yml`, `build-windows.yml`, `build-aur.yml`, `build-snap.yml`, `build-flatpak.yml`, `build-wasm.yml`, `build-site.yml`), replacing `aur-package.yml` with `build-aur.yml` so all eight share one naming scheme.
- Keep `.github/workflows/release.yml` under 150 lines as an orchestrator that holds only triggers, the `platform builds -> publish -> wasm -> site -> pages` graph, `publish` (`contents: write`), and `pages` (`pages: write`, `id-token: write`). Extract the `publish` job's inline scripts into `.github/scripts/release-publish-prep.ps1` and `.github/scripts/release-checksums.sh`.
- Give each `build-*.yml` both `workflow_call` and `workflow_dispatch` triggers with `ref` and JSON `runner` inputs (`runs-on: ${{ fromJSON(inputs.runner || '<default>') }}`).
- Give `build-aur.yml`, `build-snap.yml`, and `build-flatpak.yml` an optional `linux_run_id` input (`actions: read`) so they reuse the same-run `linux-packages` artifact under `release.yml` and can run standalone via `workflow_dispatch` from an earlier `build-linux` or `release` run without rebuilding Rust (#3773).
- Use `wasm_run` on `build-site.yml` and `release.yml`, and keep `app_run_id` on `release.yml` as a compatibility alias for `#3276`.
- Set short artifact retention: 7 days on platform package artifacts, 14 days on `wasm-app`, and 1 day on the GitHub Pages artifact.
- Pass optional signing/notarization secrets explicitly by name from `release.yml` to `build-macos.yml` and `build-windows.yml` only; never use `secrets: inherit`.
- Per maintainer decision `#5844#issuecomment-7457170288`, build macOS releases for Apple Silicon (`aarch64-apple-darwin`, `camcraft-<version>-macos-arm64.{zip,dmg}`) only by default. Split `build-macos.yml` into three jobs (`build-arm64`, `build-x86_64` gated on `intel: true` default `false`, and `package`) so opt-in universal builds compile both targets in parallel and signing secrets stay isolated to `package`.

**Why.**
Keeping inline `publish` scripts in `release.yml` pushed it to ~300 lines; extracting them into `.github/scripts/` matches `cut.yml` and `post-merge.yml` and keeps `release.yml` readable under 150 lines. Supporting `linux_run_id` avoids duplicating cargo builds in Arch, Snap, and Flatpak standalone dispatches while preserving `#3773` binary SHA256 identity. Keeping `app_run_id` as an alias avoids breaking `#3276` callers while adopting `#5844`'s `wasm_run`.

**Considered and dropped.**
- Keeping `aur-package.yml` under its old name: dropped to keep the eight build workflow names consistent (`build-*.yml`).
- Building Linux binaries inside `build-aur.yml`, `build-snap.yml`, and `build-flatpak.yml` on standalone dispatch: dropped because it triples build cost and breaks `#3773` binary identity with `linux-packages`.
- Dropping `app_run_id` from `release.yml`: dropped to keep `#3276` backwards compatible.
- A longer retention for `wasm-app` only (review of head `a00b8a31d`): dropped, because the issue asks for a short retention. Consequence: a `site_only` redeploy of a past release's site with `wasm_run` / `app_run_id` works only while that run's `wasm-app` artifact exists (14 days). After that, the download in `build-site.yml` fails and nothing deploys; run `build-wasm.yml` again on the release tag (`ref`) and pass that new run id. The `wasm_run` input texts say so.

**Cost to change later.**
Low: each workflow is self-contained; renaming an input or adjusting `retention-days` touches one file and its assertion in `xtask/tests/release_site_tests.rs`.
