use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    window_icons();
    windows_icon();
}

// tools/icons.py stores the drawn PNGs in the ICO directory. Extract only the
// sizes the native window needs.
fn window_icons() {
    let path = "../../packaging/icons/ytnative.ico";
    println!("cargo:rerun-if-changed={path}");
    let ico = std::fs::read(path).expect("packaged icon");
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let out =
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo output directory"));
    for size in [24u8, 128] {
        let entry = ico[6..]
            .as_chunks::<16>()
            .0
            .iter()
            .take(count)
            .find(|e| e[0] == size && e[1] == size)
            .expect("missing window icon");
        let field = |offset| {
            u32::from_le_bytes(
                entry[offset..offset + 4]
                    .try_into()
                    .expect("ICO directory field"),
            ) as usize
        };
        let start = field(12);
        std::fs::write(
            out.join(format!("icon-{size}.png")),
            &ico[start..start + field(8)],
        )
        .expect("write window icon");
    }
}

/// Embeds packaging/icons/ytnative.ico in the Windows executable: Explorer,
/// shortcuts and the taskbar show the file's own icon, not the window's.
///
/// The resource compiler is called directly, picked by the target: windres
/// for GNU, and the Windows SDK's rc.exe for MSVC. Crates that wrap them go
/// by the build script's host, and the Windows runners' host is MSVC while
/// the target is GNU: rc.exe's output does not link with ld.
fn windows_icon() {
    let var = |name| std::env::var(name).unwrap_or_default();
    if var("CARGO_CFG_TARGET_OS") != "windows" {
        return;
    }
    let icon = Path::new(&var("CARGO_MANIFEST_DIR")).join("../../packaging/icons/ytnative.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    println!("cargo:rerun-if-env-changed=WINDRES");
    let out = Path::new(&var("OUT_DIR")).to_owned();
    let script = out.join("ytnative.rc");
    // An absolute path, so the compiler's idea of relative paths does not
    // matter; '/' needs no escaping, and the code page covers non-ASCII
    // directories.
    let icon = icon.display().to_string().replace('\\', "/");
    std::fs::write(
        &script,
        format!("#pragma code_page(65001)\n1 ICON \"{icon}\"\n"),
    )
    .expect("Could not write the resource script");
    if var("CARGO_CFG_TARGET_ENV") == "gnu" {
        with_windres(&script, &out);
    } else {
        with_rc(&script, &out);
    }
}

/// The MSVC linker takes rc.exe's output as it is. A machine that builds
/// without the Windows SDK's tools gets an executable without an icon.
fn with_rc(script: &Path, out: &Path) {
    let resource = out.join("ytnative.res");
    let built = rc_exe().is_some_and(|rc| {
        Command::new(rc)
            .arg("/nologo")
            .arg("/fo")
            .arg(&resource)
            .arg(script)
            .status()
            .is_ok_and(|status| status.success())
    });
    if built {
        println!("cargo:rustc-link-arg-bins={}", resource.display());
    } else {
        println!("cargo:warning=No rc.exe from the Windows SDK: the executable has no icon.");
    }
}

/// The newest rc.exe of the Windows SDKs installed, for this host.
fn rc_exe() -> Option<PathBuf> {
    let host = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x64"
    };
    let kits = PathBuf::from(std::env::var_os("ProgramFiles(x86)")?).join("Windows Kits/10/bin");
    let mut versions: Vec<_> = std::fs::read_dir(kits)
        .ok()?
        .filter_map(|entry| Some(entry.ok()?.path().join(host).join("rc.exe")))
        .filter(|rc| rc.is_file())
        .collect();
    versions.sort();
    versions.pop()
}

fn with_windres(script: &Path, out: &Path) {
    let var = |name| std::env::var(name).unwrap_or_default();
    let object = out.join("ytnative-icon.o");
    let arch = var("CARGO_CFG_TARGET_ARCH");
    // The object must be the target's machine, whichever windres answers.
    let machine = match arch.as_str() {
        "x86_64" => Some("--target=pe-x86-64"),
        "x86" => Some("--target=pe-i386"),
        _ => None,
    };
    let prefixed = format!("{arch}-w64-mingw32-windres");
    let windres = std::env::var("WINDRES").ok();
    let candidates = windres
        .iter()
        .map(String::as_str)
        .chain([prefixed.as_str(), "windres"]);
    let built = candidates.into_iter().any(|windres| {
        Command::new(windres)
            .args(machine)
            .arg("--input")
            .arg(script)
            .args(["--input-format=rc", "--output-format=coff", "--output"])
            .arg(&object)
            .status()
            .is_ok_and(|status| status.success())
    });
    assert!(
        built,
        "windres could not compile the icon; install MinGW's binutils or set WINDRES"
    );
    println!("cargo:rustc-link-arg-bins={}", object.display());
}
