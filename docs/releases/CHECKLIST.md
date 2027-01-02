# Publishing a version

Each step that others can see needs the explicit approval of the owner: the merge, the tag, the release.

1. The source is finished, `Cargo.toml` and `Cargo.lock` hold the version, `CHANGELOG.md` says what changed.
2. The [validation](../STATUS.md) passed on the executables of `build.ps1`, whose SHA-256 are written down.
3. The languages: each one that says `@state = complete` was [looked at in the program](../../TRANSLATING.md#looking-at-the-result): Mission Control, switcher, menus, narrow pages.
   One that was not goes back to `draft`, without a link in `README.md`, or the changelog says that it was not seen. None is behind English:
   `cargo run --example i18n -- check --release`. A language that cannot be brought up to date in time goes back to `draft`, and loses its line in `README.md` and its `.isl`: a release never announces it as complete.
4. `scripts\package-release.ps1 -From <folder of these executables> -To <folder of the release>`. It builds nothing that is delivered, and refuses a complete language that is behind, executables of another version, with a path of the computer, or that
   need the C runtime. It takes the complete languages, their guides, and leaves out the blocks marked `before the release`. A language or a document added after the validation only needs
   this step: **the executables are not built again**, and keep their SHA-256.
5. The workflow *Installer* passed on this source. In an account or a computer without TabSpace, the installer is run by hand, in each language: pages, installation, removal.
   Extract the archive in an empty folder. The SHA-256 of the two executables are those of step 2. TabSpace starts, gathers two windows, and quits.
6. **Approval**, then: pull request, check `checks` green, merge into `main`.
7. The commit of `main` holds the same source as the validated one: `git diff <validated commit> origin/main -- src Cargo.toml Cargo.lock .cargo build.rs locales/en.lang ":!src/bin/bench"` says nothing.
8. **Approval**, then: tag `v<version>` on this commit. A pushed tag can no longer be moved.
9. **Approval**, then: release on GitHub from this tag, marked **pre-release** for an alpha, with the notes of this folder, the installer, the portable archive and `SHA256SUMS.txt`.
10. Download both from GitHub and compare their SHA-256. Open the links of its `README.md`: they lead to the tag.
11. Remove "candidate, not released" in `CHANGELOG.md`, the word "Draft" in the notes, the blocks `before the release` in every `README.md` and `QUICKSTART.md`.
    Run `scripts\update-readme-downloads.ps1` after publication. It checks the newest public release (including alphas) against `Cargo.toml` and the three uploaded assets,
    then updates both downloads, filenames, release notes and checksum links across all languages. Run it again with `-Check` to verify without writing.
    Review the translated pages against the final English pages, run `acknowledge --document` for each one and repeat `cargo run --example i18n -- check --release`.
    Bring `ROADMAP.md`, `docs/STATUS.md` and `docs/READINESS.md` up to date, then `docs/KNOWN-ISSUES.md`, `docs/COMPATIBILITY.md` and every list of what is "not done", "deferred" or "left for later"
    (`git grep -in "not done\|deferred\|left for later"`): a function just made must leave them. Check that the paths to the settings are still those of the program.

For 0.6.1-alpha.1, the owner accepted the older commits with a personal address, since only a rewritten history would change them, and a program that is not signed.
