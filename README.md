# rustgamearch · RGA

Русскоязычный игровой помощник для Arch Linux и Hyprland. Порт [OpenGameMate](https://github.com/Remersal/OpenGameMate) на Rust. Использует сайт ChatGPT и голосовой режим в отдельном Chromium. Нужны интернет и аккаунт с доступом к Voice. Ключ разработчика и оплата API не требуются. Действуют ограничения аккаунта на голос и изображения.

## Установка из ветки arch-rust

Нужны base-devel, Rust с Cargo, GTK 3, gtk-layer-shell, Chromium, grim и Hyprland. Для трея нужен StatusNotifierWatcher, например Quickshell.

```sh
git clone -b arch-rust https://github.com/etosheartem/rustgamearch.git
cd rustgamearch/packaging/arch
makepkg -si
```

Для запуска из корня репозитория без установки используйте `cargo run --release --locked`.

## Первый запуск

1. Откройте **RGA — Игровой помощник** или запустите `rga`. Для первого входа нажмите **Войти в ChatGPT**. В обычном окне Chromium без подключения отладчика войдите в аккаунт и закройте окно этого профиля.
2. Нажмите **Открыть Voice**. RGA запустит Chromium с тем же отдельным профилем и подключит управление страницей. Разрешите микрофон сайту и включите голосовой режим со встроенным полем ввода. Оставьте открытой одну вкладку ChatGPT в профиле RGA. Нажмите **Проверить Voice**. Проверка ищет элементы голосового режима и поле ввода без захвата и отправки экрана.
3. Выберите монитор и режим. Закройте личные окна и отключите чувствительные уведомления. Разрешите отправку всего экрана и нажмите **Начать**.
4. Сверните окно в трей. Оверлей показывает состояние на выбранном мониторе и пропускает клики в игру. **Отправить кадр** работает во время сеанса.
5. **Остановить** выключает захват. Крестик при доступном трее только скрывает окно. **Выйти** завершает RGA и закрывает выделенный Chromium.

## Режимы

- **После паузы** — один кадр после непрерывного ожидания. Для нового кадра нужна активность разговора.
- **По интервалу** — повтор через 10, 15, 30 или 60 секунд с отсрочкой на время обнаруженной активности.
- **При смене сцены** — после выбранной задержки берётся опорный кадр. RGA сравнивает яркость на сетке 48 × 27. Изменение более 10 % ячеек более чем на 24 уровня запускает отправку. Интервал ограничивает частоту отправок.

Для ручного кадра можно добавить в конфигурацию Hyprland свободную комбинацию, например `bind = SUPER SHIFT, F8, exec, pkill -USR1 -x rga`. Программа не меняет сочетания клавиш сама.

## Ограничения и приватность

RGA передаёт в ChatGPT JPEG всего выбранного монитора до 1920 × 1080, включая окна поверх игры и уведомления. Кадры обрабатываются в памяти. У Chromium остаётся отдельный профиль в `~/.local/share/rustgamearch/chromium`. Отправленные изображения могут сохраниться в чате. Остановка не отзывает уже загруженное вложение. При ошибке проверьте черновик перед перезапуском.

Проверка паузы использует состояния кнопок и медиаплееров страницы. Она может пропустить речь, особенно если сайт воспроизводит звук через WebRTC без видимого плеера. Звук и ответы RGA не записывает. Статус отправки означает исчезновение вложения после нажатия кнопки. Получение изображения моделью и голосовой ответ нужно проверить в своём сеансе. При изменении сайта адаптер может перестать работать. Учитывайте правила игры и используемых сервисов.

## Проверки

`cargo test --locked` запускает локальные тесты, включая отправку искусственных кадров на тестовую страницу Chromium. `cargo test --locked -- --include-ignored --test-threads=1` дополнительно открывает chatgpt.com без отправки, проверяет оверлей и трей, захватывает каждый монитор в память. Запускайте расширенную проверку с закрытым RGA и выключенным Voice.

---

## Исходная документация OpenGameMate для Windows

[简体中文](README.zh-CN.md)

<p align="center">
  <img src="assets/OpenGameMate.AppIcon.png" width="128" alt="OpenGameMate icon">
</p>

<h1 align="center">OpenGameMate</h1>

<p align="center"><strong>Let ChatGPT Voice watch your gameplay and chat like a gaming buddy.</strong></p>

<p align="center">
  <a href="https://github.com/Remersal/OpenGameMate/actions/workflows/ci.yml"><img src="https://github.com/Remersal/OpenGameMate/actions/workflows/ci.yml/badge.svg" alt="CI build"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Remersal/OpenGameMate" alt="MIT License"></a>
  <img src="https://img.shields.io/badge/platform-Windows-0078D4?logo=windows11&amp;logoColor=white" alt="Windows">
  <img src="https://img.shields.io/badge/.NET-8.0-512BD4?logo=dotnet&amp;logoColor=white" alt=".NET 8">
  <a href="https://github.com/Remersal/OpenGameMate/releases/tag/v0.1.0"><img src="https://img.shields.io/github/v/release/Remersal/OpenGameMate?include_prereleases&amp;label=release" alt="Latest Release"></a>
</p>

<p align="center">
  <a href="https://github.com/Remersal/OpenGameMate/releases/download/v0.1.0/OpenGameMate-Setup-0.1.0.exe"><strong>Installer</strong></a> ·
  <a href="https://github.com/Remersal/OpenGameMate/releases/download/v0.1.0/OpenGameMate-v0.1.0-win-x64.zip"><strong>Portable</strong></a> ·
  <a href="#demo"><strong>Demo</strong></a> ·
  <a href="docs/RELEASE_NOTES_0.1.0.md"><strong>Documentation</strong></a> ·
  <a href="README.zh-CN.md"><strong>简体中文</strong></a>
</p>

<p align="center">
  An open-source Windows desktop app that uses the ChatGPT website and Voice session you sign in to yourself—no developer API key required.<br>
  After the conversation becomes idle, it sends the latest game screen so the AI can respond, tease, or start a new topic naturally.<br>
  You stay in control of sign-in, Voice, screen capture, and when companion mode runs.
</p>

> **OpenGameMate is an independent open-source project and is not affiliated with or endorsed by OpenAI.**

## Demo

Watch real OpenGameMate promotional footage online:

- [English promo video — 24 seconds](https://remersal.github.io/OpenGameMate/demo/#english)
- [Chinese promo video — 40 seconds](https://remersal.github.io/OpenGameMate/demo/#chinese)

The recordings show live gameplay, ChatGPT Voice, and OpenGameMate's screen-aware companion flow. No simulated product interface is used. To record another real demonstration, follow the [demo recording guide](docs/DEMO_RECORDING_GUIDE.md).

## Core features

- Works alongside a ChatGPT Voice conversation that you start and control.
- Automatically updates the conversation with the latest game screen after a continuous idle period.
- Defers automatic sending while Voice or the page is busy, helping avoid interruptions.
- Supports user-triggered screenshots from the app, tray, or a configurable global hotkey.
- Keeps ChatGPT sign-in in a dedicated WebView2 browser environment.
- Does not read chat history, replies, cookies, tokens, or voice content.

## Download and quick start

> **v0.1.0 Early Preview is available.** This is a public testing build, not a claim of universal compatibility.

- [Download the Windows x64 installer](https://github.com/Remersal/OpenGameMate/releases/download/v0.1.0/OpenGameMate-Setup-0.1.0.exe)
- [Download the Windows x64 portable ZIP](https://github.com/Remersal/OpenGameMate/releases/download/v0.1.0/OpenGameMate-v0.1.0-win-x64.zip)
- [View SHA-256 checksums](https://github.com/Remersal/OpenGameMate/releases/download/v0.1.0/SHA256SUMS.txt)
- [Read the GitHub Release](https://github.com/Remersal/OpenGameMate/releases/tag/v0.1.0)

The installer is currently **not Authenticode-signed**, so Windows may show an unknown-publisher or reputation warning. Installation also requires explicit acknowledgement of the possible game-account risk. The portable package is framework-dependent and requires .NET 8 Desktop Runtime and WebView2 Runtime.

After installing or extracting:

1. Start OpenGameMate. It does not open ChatGPT or capture the screen automatically.
2. Select **Open ChatGPT**, sign in yourself, and start Voice.
3. Confirm Voice in OpenGameMate, then start companion mode and accept the primary-display capture notice.
4. Keep playing and talking. After the selected idle period, OpenGameMate can send the newest screen; you can also trigger a screenshot manually.

## How it works

```text
You play and talk
        ↓
ChatGPT Voice and the page become continuously idle
        ↓
OpenGameMate captures the latest primary-display image
        ↓
The image and a short prompt are sent to your ChatGPT conversation
        ↓
ChatGPT can react to the screen or start a new topic
```

The idle wait can be set to 10, 15, 30, or 60 seconds (default: 10). Nothing is captured or inserted before the full wait completes. One continuous idle period triggers at most once and is rearmed after activity resumes.

## Privacy and safety

- Sign-in, microphone permission, Voice startup, and companion-mode startup require user participation.
- Screen capture is limited to the primary display and one temporary PNG, which is removed after the submission attempt.
- OpenGameMate does not read ChatGPT replies, history, account details, cookies, tokens, full page HTML, microphone audio, or system audio.
- It does not inject into games, read game memory, simulate global input, or bypass anti-cheat, verification, quotas, or protected content.
- Third-party companion or automation tools may still conflict with game or platform rules and may lead to warnings, restrictions, suspension, or bans.

Read the complete [Privacy Policy](PRIVACY.md) and [Security Policy](SECURITY.md) before use. The archived [Phase 0 feasibility report](docs/PHASE0_FEASIBILITY_REPORT.md) records the original technical evidence and limitations.

## Known limitations

- Windows 10 version 19041 or newer is required, together with .NET 8 Desktop Runtime and a current Microsoft Edge WebView2 Runtime for packaged builds.
- Capture currently targets the primary display only. Exclusive fullscreen, protected content, display drivers, and anti-cheat behavior can affect results.
- ChatGPT page structure, Voice availability, image upload support, account quotas, regional access, and platform policy can change.
- The built-in page rules are used while maintainer-owned signing trust anchors for remote rule updates are still being prepared.
- Targeted live checks and user RC acceptance have passed, but public compatibility reports across more systems and games are still needed.

See the [v0.1.0 Release Notes](docs/RELEASE_NOTES_0.1.0.md) and [test plan](docs/V0.1_TEST_PLAN.md) for the detailed evidence boundary.

## Build from source

Requirements: Windows 10 version 19041 or newer, [.NET 8 SDK](https://dotnet.microsoft.com/download/dotnet/8.0), and a current [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).

```powershell
dotnet restore .\OpenGameMate.sln
.\scripts\Validate-ReleaseMetadata.ps1
dotnet build .\OpenGameMate.sln -c Release
dotnet test .\tests\OpenGameMate.Tests\OpenGameMate.Tests.csproj -c Release --no-build
dotnet run --project .\src\OpenGameMate.App\OpenGameMate.App.csproj -c Release
```

Portable data mode:

```powershell
OpenGameMate.App.exe --portable
```

Installed mode stores operational data under `%LocalAppData%\OpenGameMate\`; portable mode uses `data\` beside the executable. See [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for development and packaging details.

## Contributing

Bug reports, compatibility results, documentation fixes, and focused contributions are welcome.

- [Open a bug or compatibility report](https://github.com/Remersal/OpenGameMate/issues/new/choose)
- [Browse existing issues](https://github.com/Remersal/OpenGameMate/issues)
- Read [CONTRIBUTING.md](CONTRIBUTING.md) before changing code or workflows.
- Report vulnerabilities using the private process described in [SECURITY.md](SECURITY.md); never post credentials, tokens, chats, or private screenshots publicly.

OpenGameMate is still an early public preview. Feedback, compatibility reports, and contributions are welcome. If you would like to follow its development, consider starring the repository.

## License and project status

OpenGameMate is available under the [MIT License](LICENSE).

**OpenGameMate is an independent open-source project and is not affiliated with or endorsed by OpenAI.** ChatGPT and OpenAI are trademarks of their respective owners.
