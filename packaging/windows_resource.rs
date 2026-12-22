// BoltJointCheck - packaging/windows_resource.rs
// Icon and version details inside the Windows programs, for their build scripts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

// The build scripts of the program and of its installer include this file.
// The resource compiler of mingw-w64 turns a script with the icon and the
// version into an object file, which the linker puts into the program.

const RESOURCE_COMPILER: &str = "x86_64-w64-mingw32-windres";

fn resource_script(icon: &std::path::Path, description: &str, file: &str) -> String {
    let version = std::env::var("CARGO_PKG_VERSION").expect("cargo sets the version");
    let numbers = version.replace('.', ",");
    let icon = icon.display();
    format!(
        r#"1 ICON "{icon}"
1 VERSIONINFO
FILEVERSION {numbers},0
PRODUCTVERSION {numbers},0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "ProductName", "BoltJointCheck"
      VALUE "FileDescription", "{description}"
      VALUE "OriginalFilename", "{file}"
      VALUE "FileVersion", "{version}"
      VALUE "ProductVersion", "{version}"
      VALUE "CompanyName", "Thorsten Schnebeck"
      VALUE "LegalCopyright", "(C) 2026 Thorsten Schnebeck, GPL-3.0-or-later"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"#
    )
}

/// Puts icon and version into the program `bin` when it is built for
/// Windows; `icon` counts from the folder of the package.
fn link_windows_resource(bin: &str, icon: &str, description: &str) {
    let folder = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets the folder");
    let icon = std::path::Path::new(&folder).join(icon);
    println!("cargo:rerun-if-changed={}", icon.display());
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    let script = out.join("resource.rc");
    let object = out.join("resource.o");
    let text = resource_script(&icon, description, &format!("{bin}.exe"));
    std::fs::write(&script, text).expect("resource script");
    let done = std::process::Command::new(RESOURCE_COMPILER)
        .arg("--input")
        .arg(&script)
        .args(["--output-format", "coff", "--output"])
        .arg(&object)
        .status()
        .expect("resource compiler of mingw-w64");
    assert!(done.success(), "resource compiler failed");
    println!("cargo:rustc-link-arg-bin={bin}={}", object.display());
}
