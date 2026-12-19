# Runs `git-contrib-sync sync --push` after you log in and once a day, with a
# Task Scheduler task. Run it again after reinstalling, or with -Remove to undo:
#   powershell -ExecutionPolicy Bypass -File utils\install-task.ps1 [-Remove]
param([switch]$Remove)
$ErrorActionPreference = 'Stop'

if ($Remove) {
    Unregister-ScheduledTask git-contrib-sync -Confirm:$false -ErrorAction SilentlyContinue
    'Removed.'
    exit
}

$exe = (Get-Command git-contrib-sync -ErrorAction SilentlyContinue).Source
if (-not $exe) {
    Write-Error 'git-contrib-sync not found, install it with: cargo install --path .'
}

# conhost --headless runs it without opening a console window.
$action = New-ScheduledTaskAction -Execute conhost.exe -Argument "--headless `"$exe`" sync --push"

$atLogOn = New-ScheduledTaskTrigger -AtLogOn -User "$env:USERDOMAIN\$env:USERNAME"
$atLogOn.Delay = 'PT10M'
$daily = New-ScheduledTaskTrigger -Daily -At 12:00

# Runs on battery too, catches up on a missed day, and gives up after
# 10 minutes in case it hangs, like on an SSH prompt nobody can answer.
$settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries `
    -StartWhenAvailable -ExecutionTimeLimit (New-TimeSpan -Minutes 10)

Register-ScheduledTask git-contrib-sync -Action $action -Trigger $atLogOn, $daily `
    -Settings $settings -Force | Out-Null

'Installed. Try it now with: Start-ScheduledTask git-contrib-sync'
'Status: Get-ScheduledTaskInfo git-contrib-sync'
