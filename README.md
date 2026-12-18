# git-contrib-sync
CLI tool to synchronize your contributions from other Git hosting websites

# Notes

- No code, diffs, file names, commit messages, branch names or repo names from work. Copy only timestamps, plus the extensions of code files if `languages` is on, and use a generic commit message. Check your employment contract, since some employers treat even activity metadata as confidential.
- No fake or extra contributions, such as a "fill my graph" mode or a multiplier. The tool is only worth having if the graph stays honest.
- No public mirror repo by default.
- No tokens in the config file. Read them from environment variables, and use read-only scopes (read_api on GitLab, read-only on GitHub).
- No async/tokio, web UI, database or background service for now. A command-line tool plus a timer is enough.
- No force-pushing or rewriting the mirror's history, and no hand-written git internals.
- Not every host at once. Finish the local-clone source completely before writing the trait's second implementation.

Worth implementing

- A dry run (plan) from day one, so you can see what would be written before writing it.
- Incremental syncs that only fetch commits newer than the last sync.
- Keeping the original timezone of each commit, so commits land on the right day.
- A per-day count mode for APIs that only give totals per day: spread N commits across that day.
- Running it on a schedule later with a systemd timer, which your Nix setup makes easy.