fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/logo.ico");
        res.set("ProductName", "Total Control");
        res.set("FileDescription", "Total Control — PC Cooling, RGB, Monitoring & Driver Checker");

        // Embed UAC requireAdministrator manifest in release builds so double-clicking shortcuts
        // or TotalControl.exe always launches elevated (while `cargo test` in dev stays UAC-free).
        if std::env::var("PROFILE").as_deref() == Ok("release") {
            res.set_manifest(
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="0.8.2.0" processorArchitecture="*" name="StrokeDot.TotalControl" type="win32"/>
  <description>Total Control — Unified PC Cooling, RGB, Monitoring and Driver Checker</description>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="requireAdministrator" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>"#,
            );
        }

        if let Err(e) = res.compile() {
            println!("cargo:warning=Could not embed Windows resource/manifest: {e}");
        }
    }
}
