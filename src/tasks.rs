use serde::{Deserialize, Serialize};
use std::os::windows::process::CommandExt;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationTask {
    pub name: String,
    pub display_name: String,
    pub state: String,
    pub description: String,
    pub author: String,
    pub user_id: String,
    pub run_level: String,
    pub execute: String,
    pub arguments: String,
    pub schedule: String,
    pub last_run: String,
    pub next_run: String,
    pub last_result: i64,
    pub last_result_text: String,
    pub is_custom: bool,
    pub is_suggested: bool,
    pub script_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleKind {
    Daily,
    Weekdays,
    AtLogon,
}

#[derive(Debug, Clone)]
pub struct NewTaskRequest {
    pub name: String,
    pub command: String,
    pub schedule_kind: ScheduleKind,
    pub hour: u8,
    pub minute: u8,
    pub headless: bool,
    pub description: String,
}

fn run_ps(script: &str) -> Result<String, String> {
    let output = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Failed to launch PowerShell: {e}"))?;

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();

    if output.status.success() {
        Ok(stdout)
    } else {
        let msg = if !stderr.is_empty() { stderr } else { stdout };
        Err(clean_ps_error(&msg))
    }
}

fn clean_ps_error(raw: &str) -> String {
    let lower = raw.to_lowercase();
    if lower.contains("access is denied") || lower.contains("access denied") || lower.contains("0x80070005") {
        return "Access denied. This task requires Administrator privileges.".to_string();
    }
    raw.lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("Command failed.")
        .trim()
        .to_string()
}

pub fn is_elevated() -> bool {
    let script = "([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)";
    matches!(run_ps(script), Ok(s) if s.eq_ignore_ascii_case("true"))
}

pub fn relaunch_as_admin() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe_str = exe.to_string_lossy().replace('\'', "''");
    let script = format!("Start-Process -FilePath '{exe_str}' -Verb RunAs");
    run_ps(&script)?;
    Ok(())
}

pub fn open_task_scheduler() {
    let _ = Command::new("mmc.exe")
        .arg("taskschd.msc")
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

pub fn reveal_file_in_explorer(path: &str) {
    let _ = Command::new("explorer.exe")
        .args(["/select,", path])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

pub fn open_file_default(path: &str) {
    let escaped = path.replace('\'', "''");
    let _ = run_ps(&format!("Start-Process -FilePath 'notepad.exe' -ArgumentList '\"{escaped}\"'"));
}

fn ps_escape(s: &str) -> String {
    s.replace('\'', "''")
}

pub fn fetch_tasks() -> Result<Vec<AutomationTask>, String> {
    let script = r#"
$ErrorActionPreference = 'SilentlyContinue'

function Format-DaysMask([int]$mask) {
    if ($mask -eq 127) { return 'Every day' }
    if ($mask -eq 62)  { return 'Mon-Fri' }
    if ($mask -eq 65)  { return 'Weekends' }
    $names = @()
    if ($mask -band 2)  { $names += 'Mon' }
    if ($mask -band 4)  { $names += 'Tue' }
    if ($mask -band 8)  { $names += 'Wed' }
    if ($mask -band 16) { $names += 'Thu' }
    if ($mask -band 32) { $names += 'Fri' }
    if ($mask -band 64) { $names += 'Sat' }
    if ($mask -band 1)  { $names += 'Sun' }
    return ($names -join ', ')
}

function Format-Triggers($triggers) {
    if (-not $triggers -or $triggers.Count -eq 0) { return 'Manual / On demand' }
    $parts = @()
    $dailyTimes = @()
    $weeklyGroups = @{}

    foreach ($tr in $triggers) {
        if ($tr.Enabled -eq $false) { continue }
        $cls = $tr.CimClass.CimClassName
        $timeStr = ''
        if ($tr.StartBoundary) {
            try {
                $dt = [DateTime]::Parse($tr.StartBoundary)
                $timeStr = $dt.ToString('h:mm tt')
            } catch {}
        }
        switch ($cls) {
            'MSFT_TaskBootTrigger'  { $parts += 'At startup' }
            'MSFT_TaskLogonTrigger' { $parts += 'At logon' }
            'MSFT_TaskIdleTrigger'  { $parts += 'When idle' }
            'MSFT_TaskDailyTrigger' {
                if ($timeStr) { $dailyTimes += $timeStr } else { $parts += 'Daily' }
            }
            'MSFT_TaskWeeklyTrigger' {
                $days = Format-DaysMask ([int]$tr.DaysOfWeek)
                if (-not $weeklyGroups.ContainsKey($days)) { $weeklyGroups[$days] = @() }
                if ($timeStr) { $weeklyGroups[$days] += $timeStr }
            }
            default {
                if ($timeStr) { $parts += "At $timeStr" } else { $parts += 'Scheduled' }
            }
        }
    }

    if ($dailyTimes.Count -gt 0) {
        $parts += "Daily at $($dailyTimes -join ', ')"
    }
    foreach ($k in $weeklyGroups.Keys) {
        $ts = $weeklyGroups[$k]
        if ($ts.Count -gt 0) {
            $parts += "$k at $($ts -join ', ')"
        } else {
            $parts += $k
        }
    }
    if ($parts.Count -eq 0) { return 'No active triggers' }
    return ($parts -join ' · ')
}

function Format-ResultCode([int64]$code) {
    switch ($code) {
        0          { return 'Success' }
        267009     { return 'Running' }
        267011     { return 'Never run' }
        267014     { return 'Stopped' }
        -2147024891 { return 'Access denied' }
        default    { return ('Code 0x' + ([uint32]($code -band 0xFFFFFFFF)).ToString('X')) }
    }
}

function Is-VendorTask($name, $author) {
    $vendorPatterns = @(
        '^MicrosoftEdgeUpdate',
        '^BraveSoftwareUpdate',
        '^GoogleUpdate',
        '^OneDrive ',
        '^ZoomUpdateTask',
        '^NVIDIA App SelfUpdate',
        '^NvProfileUpdater',
        '^Adobe',
        '^Opera ',
        '^Mozilla '
    )
    foreach ($p in $vendorPatterns) {
        if ($name -match $p) { return $true }
    }
    if ($author -and ($author -match 'Microsoft|NVIDIA|Zoom|Google|Adobe|Brave')) {
        return $true
    }
    return $false
}

function Extract-ScriptPath($exe, $args) {
    $combined = "$exe $args"
    if ($combined -match '([A-Za-z]:\\[^"\r\n]+\.(?:ps1|bat|cmd|vbs|py))') {
        return $matches[1]
    }
    return $null
}

$tasks = Get-ScheduledTask -TaskPath '\'
$out = @()
foreach ($t in $tasks) {
    $info = $t | Get-ScheduledTaskInfo
    $act = $t.Actions | Select-Object -First 1
    $exe = if ($act) { [string]$act.Execute } else { '' }
    $arg = if ($act) { [string]$act.Arguments } else { '' }
    $lastRun = 'Never'
    if ($info -and $info.LastRunTime -and $info.LastRunTime.Year -gt 2000) {
        $lastRun = $info.LastRunTime.ToString('ddd d MMM, h:mm tt')
    }
    $nextRun = '—'
    if ($info -and $info.NextRunTime -and $info.NextRunTime.Year -gt 2000) {
        $nextRun = $info.NextRunTime.ToString('ddd d MMM, h:mm tt')
    }
    $lastCode = if ($info) { [int64]$info.LastTaskResult } else { 0 }
    $isVendor = Is-VendorTask $t.TaskName $t.Author
    $friendly = ($t.TaskName -replace '_', ' ').Trim()
    $rawDesc = [string]$t.Description
    $isSuggested = $rawDesc -match '^\s*\[Suggested\]'
    $cleanDesc = ($rawDesc -replace '^\s*\[Suggested\]\s*', '').Trim()

    $out += [PSCustomObject]@{
        name             = [string]$t.TaskName
        display_name     = $friendly
        state            = [string]$t.State
        description      = $cleanDesc
        author           = [string]$t.Author
        user_id          = [string]$t.Principal.UserId
        run_level        = [string]$t.Principal.RunLevel
        execute          = $exe
        arguments        = $arg
        schedule         = Format-Triggers $t.Triggers
        last_run         = $lastRun
        next_run         = $nextRun
        last_result      = $lastCode
        last_result_text = Format-ResultCode $lastCode
        is_custom        = (-not $isVendor)
        is_suggested     = $isSuggested
        script_path      = Extract-ScriptPath $exe $arg
    }
}

ConvertTo-Json -InputObject @($out) -Depth 4 -Compress
"#;

    let json = run_ps(script)?;
    if json.is_empty() {
        return Ok(Vec::new());
    }
    let mut tasks: Vec<AutomationTask> =
        serde_json::from_str(&json).map_err(|e| format!("Failed to parse task data: {e}"))?;
    tasks.sort_by(|a, b| {
        b.is_custom
            .cmp(&a.is_custom)
            .then_with(|| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()))
    });
    Ok(tasks)
}

pub fn run_task(name: &str) -> Result<(), String> {
    let n = ps_escape(name);
    run_ps(&format!("Start-ScheduledTask -TaskName '{n}' -ErrorAction Stop"))?;
    Ok(())
}

pub fn stop_task(name: &str) -> Result<(), String> {
    let n = ps_escape(name);
    run_ps(&format!("Stop-ScheduledTask -TaskName '{n}' -ErrorAction Stop"))?;
    Ok(())
}

pub fn set_task_enabled(name: &str, enabled: bool) -> Result<(), String> {
    let n = ps_escape(name);
    let verb = if enabled {
        "Enable-ScheduledTask"
    } else {
        "Disable-ScheduledTask"
    };
    run_ps(&format!("{verb} -TaskName '{n}' -ErrorAction Stop | Out-Null"))?;
    Ok(())
}

pub fn delete_task(name: &str) -> Result<(), String> {
    let n = ps_escape(name);
    run_ps(&format!(
        "Unregister-ScheduledTask -TaskName '{n}' -Confirm:$false -ErrorAction Stop"
    ))?;
    Ok(())
}

pub fn create_task(req: &NewTaskRequest) -> Result<(), String> {
    let name = ps_escape(req.name.trim());
    if name.is_empty() {
        return Err("Please enter a name for the automation.".to_string());
    }
    let raw_cmd = req.command.trim();
    if raw_cmd.is_empty() {
        return Err("Please enter a command or script path.".to_string());
    }

    let desc = ps_escape(req.description.trim());
    let (execute, arguments) = if req.headless {
        let is_ps1 = raw_cmd.to_lowercase().ends_with(".ps1");
        let args = if is_ps1 {
            format!(
                "--headless powershell.exe -NoProfile -ExecutionPolicy Bypass -File \"{}\"",
                raw_cmd.trim_matches('"')
            )
        } else {
            format!(
                "--headless powershell.exe -NoProfile -Command \"{}\"",
                raw_cmd.replace('"', "\\\"")
            )
        };
        ("conhost.exe".to_string(), args)
    } else {
        ("powershell.exe".to_string(), format!("-NoProfile -Command \"{}\"", raw_cmd.replace('"', "\\\"")))
    };

    let exe_esc = ps_escape(&execute);
    let arg_esc = ps_escape(&arguments);
    let time_str = format!("{:02}:{:02}", req.hour.min(23), req.minute.min(59));

    let trigger_ps = match req.schedule_kind {
        ScheduleKind::Daily => {
            format!("New-ScheduledTaskTrigger -Daily -At '{time_str}'")
        }
        ScheduleKind::Weekdays => {
            format!("New-ScheduledTaskTrigger -Weekly -DaysOfWeek Monday,Tuesday,Wednesday,Thursday,Friday -At '{time_str}'")
        }
        ScheduleKind::AtLogon => "New-ScheduledTaskTrigger -AtLogOn".to_string(),
    };

    let script = format!(
        r#"
$action = New-ScheduledTaskAction -Execute '{exe_esc}' -Argument '{arg_esc}'
$trigger = {trigger_ps}
$settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -StartWhenAvailable
Register-ScheduledTask -TaskName '{name}' -Action $action -Trigger $trigger -Settings $settings -Description '{desc}' -Force -ErrorAction Stop | Out-Null
"#
    );

    run_ps(&script)?;
    Ok(())
}
