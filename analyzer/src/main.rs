use anyhow::{Context, Result};
use clap::Parser;
use serde::Serialize;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;
use zip::ZipArchive;

#[derive(Parser, Debug)]
struct Args {
    /// Path to APK to analyze
    apk: PathBuf,
}

#[derive(Debug, Serialize)]
struct ApkReport {
    apk_path: String,
    has_manifest: bool,
    native_libs: Vec<String>,
    indicators: Indicators,
    compatibility_score: u8,
    warnings: Vec<String>,
}

#[derive(Debug, Default, Serialize)]
struct Indicators {
    unity: bool,
    unreal: bool,
    openxr: bool,
    meta_xr_or_oculus: bool,
    entitlement_risk: bool,
    vulkan: bool,
    opengles: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let report = analyze_apk(args.apk)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

fn analyze_apk(path: PathBuf) -> Result<ApkReport> {
    let file = File::open(&path).with_context(|| format!("Could not open {}", path.display()))?;
    let mut zip = ZipArchive::new(file).context("APK is not a valid zip archive")?;

    let mut has_manifest = false;
    let mut native_libs = Vec::new();
    let mut names = Vec::new();

    for i in 0..zip.len() {
        let mut f = zip.by_index(i)?;
        let name = f.name().to_string();
        if name == "AndroidManifest.xml" {
            has_manifest = true;
        }
        if name.starts_with("lib/") && name.ends_with(".so") {
            native_libs.push(name.clone());
        }

        // Best-effort scan of small text-like files and names. Binary XML is handled later by patch engine.
        let mut sample = String::new();
        if f.size() < 2_000_000 {
            let mut bytes = Vec::new();
            let _ = f.read_to_end(&mut bytes);
            sample = String::from_utf8_lossy(&bytes).to_lowercase();
        }
        names.push(format!("{}\n{}", name.to_lowercase(), sample));
    }

    let haystack = names.join("\n");
    let mut indicators = Indicators::default();
    indicators.unity = haystack.contains("libunity.so") || haystack.contains("unityplayeractivity");
    indicators.unreal = haystack.contains("libue4.so") || haystack.contains("libunreal") || haystack.contains("unrealengine");
    indicators.openxr = haystack.contains("openxr") || haystack.contains("libopenxr_loader.so");
    indicators.meta_xr_or_oculus = haystack.contains("oculus") || haystack.contains("meta.xr") || haystack.contains("libovrplugin.so") || haystack.contains("ovrplatform");
    indicators.entitlement_risk = haystack.contains("entitlement") || haystack.contains("ovrplatform") || haystack.contains("users.getloggedinuser");
    indicators.vulkan = haystack.contains("vulkan");
    indicators.opengles = haystack.contains("opengles") || haystack.contains("gles");

    let mut warnings = Vec::new();
    let mut score: i32 = 50;
    if indicators.openxr { score += 25; } else { warnings.push("No OpenXR indicator detected.".into()); }
    if indicators.unity { score += 10; }
    if indicators.unreal { score += 5; }
    if indicators.meta_xr_or_oculus { score -= 20; warnings.push("Meta/Oculus runtime dependency indicators detected.".into()); }
    if indicators.entitlement_risk { score -= 30; warnings.push("Entitlement/platform-service risk detected. XRBridge will not bypass this.".into()); }
    if !has_manifest { score -= 20; warnings.push("AndroidManifest.xml not found.".into()); }
    let compatibility_score = score.clamp(0, 100) as u8;

    Ok(ApkReport {
        apk_path: path.display().to_string(),
        has_manifest,
        native_libs,
        indicators,
        compatibility_score,
        warnings,
    })
}
