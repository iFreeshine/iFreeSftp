use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));

    icons(&manifest_dir, &out_dir);

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let icon = manifest_dir.join("assets").join("AppIcon.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    let cargo_toml = manifest_dir.join("Cargo.toml");
    println!("cargo:rerun-if-changed={}", cargo_toml.display());

    let version = env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION");
    let (ver4, verstr) = version_parts(&version);

    let manifest = out_dir.join("app.manifest");
    fs::write(&manifest, MANIFEST_XML).expect("write app.manifest");

    let rc = out_dir.join("app_icon.rc");
    let obj = out_dir.join("app_icon.o");

    let icon_str = icon.to_string_lossy().replace('\\', "/");
    let manifest_str = manifest.to_string_lossy().replace('\\', "/");

    let rc_src = format!(
        r#"#pragma code_page(65001)
1 ICON "{icon}"
1 24 "{manifest}"

1 VERSIONINFO
FILEVERSION {ver4}
PRODUCTVERSION {ver4}
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "CompanyName", "iFrees"
      VALUE "FileDescription", "iFreeSftp SFTP Client"
      VALUE "FileVersion", "{verstr}"
      VALUE "InternalName", "ifreesftp"
      VALUE "LegalCopyright", "Copyright © 2026 ifrees.top"
      VALUE "OriginalFilename", "ifreesftp.exe"
      VALUE "ProductName", "iFreeSftp"
      VALUE "ProductVersion", "{verstr}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"#,
        icon = icon_str,
        manifest = manifest_str,
        ver4 = ver4,
        verstr = verstr,
    );
    fs::write(&rc, rc_src).expect("write app_icon.rc");

    let windres = find_windres();
    let status = Command::new(&windres)
        .arg(format!("--input={}", rc.display()))
        .arg(format!("--output={}", obj.display()))
        .status()
        .unwrap_or_else(|e| panic!("spawn {} failed: {e}", windres.display()));
    if !status.success() {
        panic!("windres failed to compile {}", rc.display());
    }

    println!("cargo:rustc-link-arg-bins={}", obj.display());
}

const MANIFEST_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>
"#;

fn version_parts(version: &str) -> (String, String) {
    let core = version.split(['-', '+']).next().unwrap_or(version);
    let mut nums = [0u32; 4];
    for (i, part) in core.split('.').take(4).enumerate() {
        nums[i] = part
            .parse()
            .unwrap_or_else(|_| panic!("invalid Cargo version: {version}"));
    }
    (
        format!("{},{},{},{}", nums[0], nums[1], nums[2], nums[3]),
        format!("{}.{}.{}.{}", nums[0], nums[1], nums[2], nums[3]),
    )
}

fn icons(manifest_dir: &std::path::Path, out_dir: &std::path::Path) {
    let list = manifest_dir.join("assets").join("icons.txt");
    println!("cargo:rerun-if-changed={}", list.display());

    let phosphor = manifest_dir.join("assets").join("icons-src");
    let out_icons = out_dir.join("icons");
    fs::create_dir_all(&out_icons).expect("create OUT_DIR/icons");

    let mut scaled: Vec<(String, u32, PathBuf)> = Vec::new();
    let mut entries: Vec<(String, PathBuf)> = Vec::new();

    let logo = manifest_dir.join("assets").join("TitleBarLogo.png");
    println!("cargo:rerun-if-changed={}", logo.display());
    scaled.extend(buckets(&logo, &out_icons, "app-logo"));
    let logo_dst = out_icons.join("app-logo.png");
    quantize(&logo, &logo_dst);
    entries.push(("app-logo".to_owned(), logo_dst));

    let text = fs::read_to_string(&list).expect("read assets/icons.txt");
    for line in text.lines() {
        let name = line.split('#').next().unwrap_or("").trim();
        if name.is_empty() {
            continue;
        }
        let src = phosphor.join(format!("{name}.png"));
        println!("cargo:rerun-if-changed={}", src.display());
        scaled.extend(buckets(&src, &out_icons, name));
        let dst = out_icons.join(format!("{name}.png"));
        quantize(&src, &dst);
        entries.push((name.to_owned(), dst));
    }

    let mut manifest_rs = String::from(
        "/// 构建期生成（build.rs icons()）：图标名 → 密度桶物理边长 → PNG 字节\n\
         /// （256px 源 CPU Lanczos3 下采样；运行时按 DPI 选 ≥ 需求的最小档，见 src/icons.rs）。\n",
    );
    manifest_rs.push_str("pub const SCALED: &[(&str, u32, &[u8])] = &[\n");
    for (name, side, path) in &scaled {
        manifest_rs.push_str(&format!(
            "    (\"{name}\", {side}, include_bytes!(r#\"{}\"#)),\n",
            path.display()
        ));
    }
    manifest_rs.push_str("];\n");
    manifest_rs.push_str(
        "/// 构建期生成（build.rs icons()）：图标名 → pngquant 压缩 256px PNG 字节（兜底档）。\n",
    );
    manifest_rs.push_str("pub const ENTRIES: &[(&str, &[u8])] = &[\n");
    for (name, path) in &entries {
        manifest_rs.push_str(&format!(
            "    (\"{name}\", include_bytes!(r#\"{}\"#)),\n",
            path.display()
        ));
    }
    manifest_rs.push_str("];\n");
    let gen_path = out_dir.join("icons_gen.rs");
    fs::write(&gen_path, manifest_rs).expect("write icons_gen.rs");
}

const BUCKETS: [u32; 5] = [16, 20, 24, 32, 48];

fn buckets(
    src: &std::path::Path,
    out_icons: &std::path::Path,
    name: &str,
) -> Vec<(String, u32, PathBuf)> {
    let img = image::open(src)
        .unwrap_or_else(|e| panic!("decode {} failed: {e}", src.display()))
        .to_rgba8();
    BUCKETS
        .iter()
        .map(|&side| {
            let dst = out_icons.join(format!("{name}-{side}.png"));
            image::imageops::resize(&img, side, side, image::imageops::FilterType::Lanczos3)
                .save_with_format(&dst, image::ImageFormat::Png)
                .unwrap_or_else(|e| panic!("save bucket {name}x{side} failed: {e}"));
            (name.to_owned(), side, dst)
        })
        .collect()
}

fn quantize(src: &std::path::Path, dst: &std::path::Path) {
    let pngquant = [
        PathBuf::from(r"D:\dev\pngquant\pngquant.exe"),
        PathBuf::from("pngquant"),
    ]
    .into_iter()
    .find(|c| {
        Command::new(c)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    });

    if let Some(tool) = pngquant {
        let status = Command::new(&tool)
            .args(["--quality=40-95", "--speed", "3", "--force", "--output"])
            .arg(dst)
            .arg("--")
            .arg(src)
            .status();
        if let Ok(s) = status
            && s.success()
            && dst.exists()
        {
            return;
        }
    }
    fs::copy(src, dst)
        .unwrap_or_else(|e| panic!("icon fallback copy {} failed: {e}", src.display()));
}

fn find_windres() -> PathBuf {
    let candidates = [
        PathBuf::from("windres.exe"),
        PathBuf::from(r"D:\dev\mingw64\bin\windres.exe"),
    ];
    for c in &candidates {
        if let Ok(out) = Command::new(c).arg("--version").output()
            && out.status.success()
        {
            return c.clone();
        }
    }
    panic!(
        "windres.exe not found; expected in PATH or D:\\dev\\mingw64\\bin (see dev.bat / DECISIONS.md D-009)"
    );
}
