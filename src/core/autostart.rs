//! Elevated Windows Auto-Start via Task Scheduler (`TotalControlAutoStart`).
//!
//! Using a Logon Scheduled Task with `HighestAvailable` run level lets Total Control start
//! minimized in the System Tray at Windows login with zero UAC prompts and full PawnIO fan/RGB access.

use std::path::Path;

pub const TASK_NAME: &str = "TotalControlAutoStart";

fn xml_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Builds a clean UTF-16LE-compatible Task Scheduler 1.2 XML definition for elevated logon auto-start.
/// Sets `<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>` so Windows never terminates Total Control after 72h.
pub fn build_autostart_task_xml(exe_path: &Path) -> String {
    let exe_str = xml_escape(&exe_path.to_string_lossy());
    let work_dir = exe_path
        .parent()
        .map(|p| xml_escape(&p.to_string_lossy()))
        .unwrap_or_default();

    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>StrokeDot</Author>
    <Description>Starts Total Control minimized to the System Tray with elevated hardware access (no UAC prompt).</Description>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>false</AllowHardTerminate>
    <StartWhenAvailable>true</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <IdleSettings>
      <StopOnIdleEnd>false</StopOnIdleEnd>
      <RestartOnIdle>false</RestartOnIdle>
    </IdleSettings>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>false</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <WakeToRun>false</WakeToRun>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>7</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{exe_str}</Command>
      <Arguments>--minimized</Arguments>
      <WorkingDirectory>{work_dir}</WorkingDirectory>
    </Exec>
  </Actions>
</Task>
"#
    )
}

#[cfg(windows)]
fn encode_utf16le_with_bom(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + s.len() * 2);
    out.extend_from_slice(&[0xFF, 0xFE]);
    for u in s.encode_utf16() {
        out.extend_from_slice(&u.to_le_bytes());
    }
    out
}

#[cfg(windows)]
fn schtasks_cmd() -> std::process::Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut cmd = std::process::Command::new("schtasks.exe");
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// Checks whether the `TotalControlAutoStart` Windows Scheduled Task currently exists.
pub fn is_autostart_enabled() -> bool {
    #[cfg(windows)]
    {
        schtasks_cmd()
            .args(["/Query", "/TN", TASK_NAME])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Registers or removes the elevated Windows Logon Scheduled Task for `exe_path`.
pub fn set_autostart(enabled: bool, exe_path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        if enabled {
            let xml = build_autostart_task_xml(exe_path);
            let temp_xml = std::env::temp_dir().join("TotalControlAutoStart.xml");
            std::fs::write(&temp_xml, encode_utf16le_with_bom(&xml))
                .map_err(|e| format!("Failed writing task XML: {e}"))?;

            let out = schtasks_cmd()
                .args([
                    "/Create",
                    "/TN",
                    TASK_NAME,
                    "/XML",
                    &temp_xml.to_string_lossy(),
                    "/F",
                ])
                .output();
            let _ = std::fs::remove_file(&temp_xml);

            let out = out.map_err(|e| format!("Failed running schtasks.exe: {e}"))?;
            if out.status.success() {
                Ok(())
            } else {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let detail = if !stderr.is_empty() { stderr } else { stdout };
                Err(format!(
                    "Could not enable Start with Windows (requires Administrator): {detail}"
                ))
            }
        } else {
            let out = schtasks_cmd()
                .args(["/Delete", "/TN", TASK_NAME, "/F"])
                .output()
                .map_err(|e| format!("Failed running schtasks.exe: {e}"))?;
            if out.status.success() || !is_autostart_enabled() {
                Ok(())
            } else {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                Err(format!("Could not remove auto-start task: {stderr}"))
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (enabled, exe_path);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn autostart_xml_has_highest_runlevel_unlimited_time_and_minimized_arg() {
        let exe = PathBuf::from(r"C:\Program Files\Total Control\TotalControl.exe");
        let xml = build_autostart_task_xml(&exe);
        assert!(xml.contains("<RunLevel>HighestAvailable</RunLevel>"));
        assert!(xml.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
        assert!(xml.contains("<Arguments>--minimized</Arguments>"));
        assert!(xml.contains("<Command>C:\\Program Files\\Total Control\\TotalControl.exe</Command>"));
        assert!(xml.contains("<WorkingDirectory>C:\\Program Files\\Total Control</WorkingDirectory>"));
        assert!(xml.contains("<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>"));
    }

    #[test]
    fn autostart_xml_escapes_special_path_characters() {
        let exe = PathBuf::from(r"C:\Test & Apps\TotalControl.exe");
        let xml = build_autostart_task_xml(&exe);
        assert!(xml.contains("C:\\Test &amp; Apps\\TotalControl.exe"));
    }
}
