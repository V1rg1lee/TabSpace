# Publishing a version

Each step that others can see needs the explicit approval of the owner: the merge, the tag, the release.

1. The source is finished, `Cargo.toml` and `Cargo.lock` hold the version, `CHANGELOG.md` says what changed.
2. The [validation](../STATUS.md) passed on the executables of `build.ps1`, whose SHA-256 are written down.
3. `.\pack.ps1 -From <folder of these executables> -To <folder of the release>`. It builds nothing, and refuses executables of another version, with a path of the computer, or that
   need the C runtime.
4. Extract the archive in an empty folder. The SHA-256 of the two executables are those of step 2. TabSpace starts, gathers two windows, and quits.
5. **Approval**, then: pull request, check `checks` green, merge into `main`.
6. The commit of `main` holds the same source as the validated one: `git diff <validated commit> origin/main -- src Cargo.toml Cargo.lock .cargo build.rs locales ":!src/bin/bench"` says nothing.
7. **Approval**, then: tag `v<version>` on this commit. A pushed tag can no longer be moved.
8. **Approval**, then: release on GitHub from this tag, marked **pre-release** for an alpha, with the notes of this folder, the archive and `SHA256SUMS.txt`.
9. Download the archive from GitHub and compare its SHA-256. Open the links of its `README.md`: they lead to the tag.
10. Remove "candidate, not released" in `CHANGELOG.md`, and the word "Draft" in the notes.

Before the first one, the owner also decides: whether the address of the author in the public history is acceptable as it is, since only a rewritten history would change it; whether
the unsigned program is acceptable for an alpha.
