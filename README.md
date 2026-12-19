<p align="center">
  <img src="assets/banner.svg" alt="git-contrib-sync: commits from anywhere, on your GitHub graph">
</p>

Work on GitLab, a company server or anywhere else doesn't show up on your GitHub graph. git-contrib-sync finds your commits in the repos cloned on your machine and writes a commit with the same date to a private GitHub repo, the mirror. Your graph fills in, and nothing about the work itself leaves your machine.

## What gets copied

- The date and timezone of each of your commits. Every mirror commit has the same message, `contribution`.
- With `languages` on, also the extensions of the code files each commit changed, like `rs` or `py`, so the mirror's language bar shows what you work with.

No code, file names, messages, branches or repo names. Still, check your employment contract: some employers treat even activity metadata as confidential.

## Setup

1. Create an empty **private** repo on GitHub and clone it. That's the mirror.
2. On GitHub, turn on "Include private contributions on my profile" (Settings → Public profile), or commits to a private repo won't show.
3. Copy `config.example.toml` to `~/.config/git-contrib-sync/config.toml` (`%APPDATA%\git-contrib-sync\config.toml` on Windows) and fill it in. The mirror's `email` has to be one added to your GitHub account. On Windows, put paths in single quotes, like `'C:\Users\me\repos'`, so the backslashes work.
4. Install it with `cargo install --path .`, or `nix develop -c cargo install --path .`.

## Usage

```sh
git-contrib-sync plan          # what would be written, per day and per language
git-contrib-sync sync --push   # write it to the mirror and push it
```

`sync` only adds what the mirror doesn't have yet, so run it whenever you want to catch up. Without `--push` it only writes, and pushing is up to you. Use `--config <file>` for a config somewhere else.

Repos with a remote on `github.com` are skipped, since those commits already count. Change that with `skip_hosts`.

The list of code extensions comes from GitHub's Linguist. To refresh it, run `nix shell nixpkgs#yq-go -c utils/languages.sh`.

## Run it in the background

After installing, run the script for your system once. From then on it syncs and pushes by itself, a few minutes after you log in and once a day. A day the laptop was off is caught up as soon as it's back on.

```sh
utils/install-timer.sh                                            # Linux, systemd user timer
powershell -ExecutionPolicy Bypass -File utils\install-task.ps1   # Windows, Task Scheduler
```

Run it again after reinstalling, or add `--remove` (`-Remove` on Windows) to undo it. To see how the last run went, use `journalctl --user -u git-contrib-sync` on Linux or `Get-ScheduledTaskInfo git-contrib-sync` on Windows.

Nobody is around to type a passphrase or accept GitHub's host key, so pushing has to work without asking. A deploy key that can only write to the mirror is the safest way:

1. `ssh-keygen -t ed25519 -f ~/.ssh/contrib-mirror`, with an empty passphrase.
2. Add `~/.ssh/contrib-mirror.pub` to the mirror on GitHub, under Settings → Deploy keys, with write access.
3. `git -C path/to/mirror config core.sshCommand "ssh -i ~/.ssh/contrib-mirror -o IdentitiesOnly=yes"`
4. Push the mirror once by hand, to accept GitHub's host key.

## Rules

- The graph stays honest: no made-up commits, multipliers or "fill my graph" mode.
- The mirror is private by default, and its history is never rewritten or force-pushed.
- API tokens, once there are API sources, come from environment variables with read-only scopes, never from the config file.
- Kept small on purpose: a CLI plus a timer. No async, web UI, database or daemon.

## Roadmap

- [x] Dry run with `plan`
- [x] Keep each commit's timezone, so it lands on the right day
- [x] Sync and push in the background, on Linux and Windows
- [ ] GitLab as a second source, through its API
- [ ] Incremental syncs for API sources
- [ ] A per-day count mode for APIs that only give daily totals

## License

[GPL-3.0](LICENSE)
