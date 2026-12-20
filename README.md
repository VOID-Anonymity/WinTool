# 🌑 WinTool CLI (Rust) 🦀

> **Манускрипт-форк `MalwTool` без активаторов: чистый CLI-узел для скачивания стабильных ISO, Rufus, Office и диагностики системы.**

В этом свитке выжжена вся скверна активаторов (для этого есть MAS), убран тяжёлый WinForms-костыль и оставлена только суть: образы, 4 способа призыва файлов, проверка SHA-256 (если её заявляет источник) и базовая починка системы.

---

## 📜 Быстрый призыв (готовый `exe`, как в старом `.ps1`)

Готовый бинарь уже лежит в репозитории по пути **`exe/WinTool.exe`** — собирать вручную не обязательно.

### Через PowerShell (прямой призыв с GitHub)
```powershell
$dst = "$env:TEMP\WinTool.exe"; Invoke-WebRequest -Uri "[https://raw.githubusercontent.com/](https://raw.githubusercontent.com/)<ВАШ_ЮЗЕРНЕЙМ>/<ВАШ_РЕПО>/main/exe/WinTool.exe" -OutFile $dst; &$dst
```
Через cmd.exe / Win + R (если уже клонировал репо)
DOS

"C:\Users\NoName\Desktop\WinTool\exe\WinTool.exe"

⚒️ Сборка из исходников (кратко)

Исходники лежат в корне проекта (Cargo.toml, src/main.rs), релизный бинарь копируется в exe/WinTool.exe:
```PowerShell

cargo build --release
Copy-Item ".\target\release\wintool.exe" ".\exe\WinTool.exe" -Force
```
По умолчанию скачанные файлы падают в %USERPROFILE%\Downloads\WinTool.
🗂️ Содержание свитка (что внутри)
💿 Образы систем (ISO)

    Windows 8.1 — стабильный образ (RU x64, Archive.org).

    Windows 10 — LTSC 2021 (RU) и IoT LTSC 2021 (EN) через Archive.org (плюс ветка под многостороннюю редакцию).

    Windows 11 — LTSC 2024 (RU) и IoT LTSC 2024 (EN) через Archive.org (плюс ветка под многостороннюю редакцию).

    Debian 13.8 (Trixie) — стабильные Live-образы (amd64, Xfce / Cinnamon — не netinst).

    Linux Mint — актуальные LTS-релизы (переход на официальную страницу зеркал, чтобы не тянуть HTML вместо .iso).

📦 Office и флешки

    Microsoft Office — образы Retail.img (2024, 2021, 2019, 2016).

    Rufus 4.13 — запись ISO на флешку.

🩺 Диагностика

    Запуск DISM (/Online /Cleanup-Image /RestoreHealth) и SFC (/scannow) с повышением прав.

    Драйверы в этом форке вырезаны намеренно — фокус строго на образах и проверке целостности.

🌐 Четыре способа скачивания

    Браузер — открыть ссылку/зеркало штатно.

    curl.exe — консольная загрузка с докачкой (-L -C -).

    aria2c — многопоток и резюм (если установлен в системе).

    Rust reqwest — встроенный клиент прямо внутри WinTool.exe.

Если у источника указан SHA-256 — утилита сверит хеш после загрузки; если нет — молча пропустит.
✍️ Советы мастера (справка)

    Активация: в этом репозитории её нет и не будет — используй MAS.

    Зеркала: ссылки на Archive.org и сторонние CDN со временем могут протухнуть — проверяй перед заливкой в прод.

    Git: держи target/ в .gitignore, а exe/WinTool.exe оставляй, если хочешь быстрый запуск без компиляции.
