use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::env;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone)]
struct IsoItem {
    id: &'static str,
    title: &'static str,
    url: &'static str,
    filename: &'static str,
    direct_file: bool,
    sha256: Option<&'static str>,
}

fn catalog() -> Vec<IsoItem> {
    vec![
        IsoItem {
            id: "1",
            title: "Windows 8.1 RU x64 ISO (Archive.org)",
            url: "https://archive.org/download/windows8_1_ru/Win8.1_Russian_x64.iso",
            filename: "Win8.1_Russian_x64.iso",
            direct_file: true,
            sha256: None,
        },
        IsoItem {
            id: "2",
            title: "Windows 10 LTSC 2021 RU ISO (Archive.org)",
            url: "https://archive.org/download/windows10_ltsc_2021_ru/ru-ru_windows_10_enterprise_ltsc_2021_x64_dvd_5044a1e7.iso",
            filename: "ru-ru_windows_10_enterprise_ltsc_2021_x64_dvd_5044a1e7.iso",
            direct_file: true,
            sha256: None,
        },
        IsoItem {
            id: "3",
            title: "Windows 10 IoT LTSC 2021 EN ISO (Archive.org)",
            url: "https://archive.org/download/en-us_windows_10_iot_enterprise_ltsc_2021_x64_dvd_257ad90f_20260322/en-us_windows_10_iot_enterprise_ltsc_2021_x64_dvd_257ad90f.iso",
            filename: "en-us_windows_10_iot_enterprise_ltsc_2021_x64_dvd_257ad90f.iso",
            direct_file: true,
            sha256: None,
        },
        IsoItem {
            id: "4",
            title: "Windows 11 LTSC 2024 RU ISO (Archive.org)",
            url: "https://archive.org/download/windows11_ltsc_2024_ru/ru-ru_windows_11_enterprise_ltsc_2024_x64_dvd_f9af5773.iso",
            filename: "ru-ru_windows_11_enterprise_ltsc_2024_x64_dvd_f9af5773.iso",
            direct_file: true,
            sha256: None,
        },
        IsoItem {
            id: "5",
            title: "Windows 11 IoT LTSC 2024 EN ISO (Archive.org)",
            url: "https://archive.org/download/en-us_windows_11_iot_enterprise_ltsc_2024_x64_dvd_f6b14814_202603/en-us_windows_11_iot_enterprise_ltsc_2024_x64_dvd_f6b14814.iso",
            filename: "en-us_windows_11_iot_enterprise_ltsc_2024_x64_dvd_f6b14814.iso",
            direct_file: true,
            sha256: None,
        },
        IsoItem {
            id: "6",
            title: "Debian 13.8 Trixie Live Xfce amd64 ISO (без netinst)",
            url: "https://ftp.osuosl.org/debian-cdimage/current-live/amd64/iso-hybrid/debian-live-13.8.0-amd64-xfce.iso",
            filename: "debian-live-13.8.0-amd64-xfce.iso",
            direct_file: true,
            sha256: None,
        },
        IsoItem {
            id: "7",
            title: "Debian 13.8 Trixie Live Cinnamon amd64 ISO (без netinst)",
            url: "https://ftp.osuosl.org/debian-cdimage/current-live/amd64/iso-hybrid/debian-live-13.8.0-amd64-cinnamon.iso",
            filename: "debian-live-13.8.0-amd64-cinnamon.iso",
            direct_file: true,
            sha256: None,
        },
        IsoItem {
            id: "8",
            title: "Linux Mint 27 Adrien / 22.3 Zena LTS (страница скачивания)",
            url: "https://linuxmint.com/download_all.php",
            filename: "linuxmint-download.html",
            direct_file: false,
            sha256: None,
        },
        IsoItem {
            id: "9",
            title: "Office 2024 Retail IMG (RU)",
            url: "https://officecdn.microsoft.com/db/492350f6-3a01-4f97-b9c0-c7c6ddf67d60/media/ru-ru/ProPlus2024Retail.img",
            filename: "ProPlus2024Retail.img",
            direct_file: true,
            sha256: None,
        },
        IsoItem {
            id: "10",
            title: "Office 2021 Retail IMG (RU)",
            url: "https://officecdn.microsoft.com/db/492350f6-3a01-4f97-b9c0-c7c6ddf67d60/media/ru-ru/ProPlus2021Retail.img",
            filename: "ProPlus2021Retail.img",
            direct_file: true,
            sha256: None,
        },
        IsoItem {
            id: "11",
            title: "Office 2019 Retail IMG (RU)",
            url: "https://officecdn.microsoft.com/db/492350f6-3a01-4f97-b9c0-c7c6ddf67d60/media/ru-ru/ProPlus2019Retail.img",
            filename: "ProPlus2019Retail.img",
            direct_file: true,
            sha256: None,
        },
        IsoItem {
            id: "12",
            title: "Office 2016 Retail IMG (RU)",
            url: "https://officecdn.microsoft.com/db/492350f6-3a01-4f97-b9c0-c7c6ddf67d60/media/ru-ru/ProPlusRetail.img",
            filename: "ProPlusRetail.img",
            direct_file: true,
            sha256: None,
        },
        IsoItem {
            id: "13",
            title: "Rufus 4.13 EXE",
            url: "https://github.com/pbatard/rufus/releases/download/v4.13/rufus-4.13.exe",
            filename: "rufus-4.13.exe",
            direct_file: true,
            sha256: None,
        },
    ]
}

fn default_out_dir() -> PathBuf {
    let profile = env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\NoName".into());
    PathBuf::from(profile).join("Downloads").join("WinTool")
}

fn prompt(msg: &str) -> String {
    print!("{msg}");
    let _ = io::stdout().flush();
    let mut s = String::new();
    let _ = io::stdin().read_line(&mut s);
    s.trim().to_string()
}

fn verify_sha256_if_present(path: &Path, expected: Option<&str>) -> Result<()> {
    let Some(exp) = expected else {
        println!("ℹ️ Хэш от источника не задан — проверку скипаю.");
        return Ok(());
    };
    let mut f = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 1024 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let actual = format!("{:x}", hasher.finalize());
    if actual.eq_ignore_ascii_case(exp) {
        println!("✅ SHA-256 совпал: {actual}");
        Ok(())
    } else {
        anyhow::bail!("❌ Хэш не совпал! Ожидалось {exp}, получено {actual}");
    }
}

fn open_in_browser(url: &str) -> Result<()> {
    Command::new("cmd").args(["/C", "start", "", url]).status()?;
    println!("🌐 Открыл в браузере: {url}");
    Ok(())
}

fn download_item(item: &IsoItem, method: &str, out_dir: &Path) -> Result<()> {
    if !item.direct_file {
        println!("ℹ️ Для этого пункта прямого стабильного .iso-линкa в поиске не было — открываю страницу выбора зеркала.");
        return open_in_browser(item.url);
    }

    fs::create_dir_all(out_dir)?;
    let out_file = out_dir.join(item.filename);

    match method {
        "1" => {
            open_in_browser(item.url)?;
            return Ok(());
        }
        "2" => {
            let status = Command::new("curl.exe")
                .args(["-L", "-C", "-", item.url, "-o", out_file.to_str().unwrap()])
                .status()
                .context("Не найден curl.exe")?;
            if !status.success() {
                anyhow::bail!("curl завершился с ошибкой");
            }
        }
        "3" => {
            let status = Command::new("aria2c")
                .args([
                    "-x", "8", "-s", "8", "-c",
                    "-d", out_dir.to_str().unwrap(),
                    "-o", item.filename,
                    item.url,
                ])
                .status()
                .context("Не найден aria2c")?;
            if !status.success() {
                anyhow::bail!("aria2c завершился с ошибкой");
            }
        }
        "4" => {
            let mut resp = reqwest::blocking::get(item.url)?;
            let mut file = File::create(&out_file)?;
            io::copy(&mut resp, &mut file)?;
            println!("🦀 Скачано через reqwest -> {}", out_file.display());
        }
        _ => anyhow::bail!("Неверный способ скачивания"),
    }

    verify_sha256_if_present(&out_file, item.sha256)?;
    Ok(())
}

fn run_diagnostics() -> Result<()> {
    println!("🩺 Запускаю диагностику (DISM / SFC)...");
    let _ = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Start-Process powershell -Verb RunAs -ArgumentList 'DISM /Online /Cleanup-Image /RestoreHealth; sfc /scannow; pause'",
        ])
        .status()?;
    Ok(())
}

fn main() -> Result<()> {
    let out_dir = default_out_dir();
    let items = catalog();

    loop {
        println!("\n=== WinTool CLI (Rust) ===");
        println!("Папка загрузок: {}", out_dir.display());
        for it in &items {
            println!("  [{:>2}] {}", it.id, it.title);
        }
        println!("  [ D] Диагностика (DISM / SFC)");
        println!("  [ 0] Выход");

        let choice = prompt("Выбор: ");
        if choice == "0" {
            break;
        }
        if choice.eq_ignore_ascii_case("d") {
            let _ = run_diagnostics();
            continue;
        }
        if let Some(item) = items.iter().find(|i| i.id == choice) {
            println!("Способ: [1] Браузер  [2] curl  [3] aria2c  [4] Rust reqwest");
            let method = prompt("Способ [2]: ");
            let method = if method.is_empty() { "2" } else { method.as_str() };
            if let Err(e) = download_item(item, method, &out_dir) {
                println!("💥 Ошибка: {e}");
            }
        }
    }
    Ok(())
}