#!/usr/bin/env bash
# Runs `git-contrib-sync sync --push` after you log in and once a day, with a
# systemd user timer. Run it again after reinstalling, or with --remove to undo.
set -euo pipefail

units=${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user
service=$units/git-contrib-sync.service
timer=$units/git-contrib-sync.timer

if [[ ${1:-} == --remove ]]; then
    systemctl --user disable --now git-contrib-sync.timer || true # not installed
    rm -f "$service" "$timer"
    systemctl --user daemon-reload
    echo "Removed."
    exit
fi

bin=$(command -v git-contrib-sync) || {
    echo "git-contrib-sync not found, install it with: cargo install --path ." >&2
    exit 1
}

mkdir -p "$units"

cat >"$service" <<EOF
[Unit]
Description=Sync contributions to the GitHub mirror

[Service]
Type=oneshot
ExecStart="$bin" sync --push
EOF

# Persistent=true runs a missed day as soon as the laptop is back on.
cat >"$timer" <<EOF
[Unit]
Description=Run git-contrib-sync after login and once a day

[Timer]
OnStartupSec=10min
OnCalendar=daily
Persistent=true

[Install]
WantedBy=timers.target
EOF

systemctl --user daemon-reload
systemctl --user enable --now git-contrib-sync.timer
echo "Installed. Try it now with: systemctl --user start git-contrib-sync"
echo "Logs: journalctl --user -u git-contrib-sync"
