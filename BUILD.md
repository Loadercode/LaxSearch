# LaxSearch 0.2.0

Читайте README.txt о запуске, приватности и ограничениях. Нужны Windows x64 и актуальный [Microsoft WebView2 Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/#download-section). Это оболочка на Rust для WebView2, не собственный HTML-движок. Интерфейс написан на HTML, CSS и JavaScript и не требует npm для запуска или сборки.

## Локальная сборка на Windows

1. Установите [Rust stable MSVC](https://rustup.rs), Visual Studio Build Tools с C++ и Windows SDK, [NSIS 3](https://nsis.sourceforge.io/Download).
2. Откройте **Developer PowerShell for Visual Studio (x64)** в корне исходников. Проверьте, что на PATH есть cargo, rc.exe и link.exe.
3. Выполните `rustup target add x86_64-pc-windows-msvc`, затем `.\build.ps1`. Первой сборке требуется доступ к crates.io. При повторной сборке переместите старую папку dist/app, чтобы в пакет не попали лишние файлы.
4. Ищите приложение в dist/app, установщик в dist. MSVC статически связывает загрузчик WebView2, не сам Runtime.

## Как собран приложенный дистрибутив

Кросс-сборка Rust 1.100.1 под x86_64-pc-windows-gnu, MinGW-w64, GNU windres и NSIS 3.11. В исходниках уже есть готовые файлы SVG, WebP, ICO и BMP. Генератор авторских пейзажей: `node design/scenes.cjs`. Для собственного GNU-билда нужен также WebView2Loader.dll x64 из вывода build-скрипта webview2-com-sys. Пример для Linux с установленным инструментарием, из чистой папки:

```sh
rustup target add x86_64-pc-windows-gnu
cargo test --locked
cargo build --locked --release --target x86_64-pc-windows-gnu
mkdir -p dist/app/example
output=target/x86_64-pc-windows-gnu/release
cp "$output"/LaxSearch.exe README.txt LICENSE.txt THIRD-PARTY.txt dist/app/
cp "$(find "$output"/build -path '*/out/x64/WebView2Loader.dll' -print -quit)" dist/app/
cp -R ui dist/app/
cp examples/reader/* dist/app/example/
makensis -INPUTCHARSET UTF8 installer/LaxSearch.nsi
```

Для альтернативных имён утилит можно указать CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER, WINDRES и WINDRES_CPP. Установщику нужен полностью подготовленный dist/app, включая ui. Запуск cargo run напрямую без папки ui рядом с EXE не поддерживается.

## Устройство

- src/native.rs: один STA-поток Win32, очередь команд и событий, два отдельных WebView2-профиля. Вкладки открываются асинхронно. Команды UI отбрасывают запоздавшие события закрытых вкладок.
- src/native/views.rs: адрес локальной оболочки, фильтры открытого HTTP и WS, события страниц и горячие клавиши. Сайты не получают программный мост. Расширения загружаются только в профиль сайтов.
- src/native/extensions.rs: API профиля WebView2 для добавления распакованных расширений, списка, переключения и удаления.
- src/discover.rs: поиск локальных пакетов Manifest V3, проверка версии, чтение локализованных названий, ограниченное копирование выбранного пакета. В тестах используются только временные вымышленные профили.
- src/native/economy.rs: TrySuspend / Resume и целевой уровень памяти WebView2 на фоне, без принудительного удаления документов.
- src/native/tools.rs: настройки сайтов, поиск, масштаб, отключение звука, загрузки, удаление данных движка.
- src/policy.rs: повторная проверка нативных команд, ограничение формата прокси, сохранение настроек.
- ui/library.js: история и загрузки в IndexedDB, фильтры, перемещение и восстановление вкладок, закладки и дополнительные настройки.
- ui/: реальная домашняя страница, панели, модальные окна, управление вкладками. Используются IndexedDB и localStorage. Для фавиконов используются HTTPS-запросы в отдельном профиле интерфейса с теми же параметрами прокси. Стартовые символы локальны.
- installer/: сценарий NSIS, иконка и изображение приветствия. В новой системе мастер предлагает перейти к Microsoft для установки WebView2, но не скачивает и не исполняет программы самостоятельно.
- examples/reader/: демонстрационное расширение Manifest V3, применяется только на статьях Wikipedia. Образец не устанавливается без явного действия.

## Эмблема и обложки

Исходник знака: ui/mark.svg; ICO содержит 16, 24, 32, 48, 64, 128 и 256 px. Пример повторного рендера в каталоге проекта (Inkscape, ImageMagick):

    inkscape ui/mark.svg --export-filename=mark.png --export-width=512
    magick mark.png -define icon:auto-resize=256,128,64,48,32,24,16 installer/lax.ico
    inkscape design/welcome.svg --export-filename=welcome.png --export-width=492
    magick welcome.png -resize 164x314! -alpha off -type TrueColor BMP3:installer/welcome.bmp

Исходник обложки «Сумерки» в design/alpine.svg. Статичное изображение на главной и миниатюры предварительно растеризованы для снижения стоимости отрисовки.

## Проверки этой версии

Пройдены `cargo test --locked` на Linux, `cargo build --locked --release --target x86_64-pc-windows-gnu`, проверка JS и автономные тесты страницы в Chromium с тестовой заменой моста WebView2. Проверены структура PE, сборка NSIS и соответствие содержимого установщика файлам приложения. Лицензионные сведения приложены. Сравнивались байты DLL из webview2-com-sys и SDK Microsoft.Web.WebView2 1.0.3800.47.

Для тестов UI установите Python 3.10+, Playwright и Chromium. Выполните `python -m pip install playwright`, `python -m playwright install chromium`, затем `python tests/ui.py`. Можно задать переменной окружения CHROMIUM путь к установленному Chromium. Скрипт использует настоящий UI, тестовую замену транспорта COM и локальные ответы вместо внешних сайтов; он не проверяет работу нативного движка.

**Не проверялись** запуск на Windows, MSVC-сценарий, клики в мастере установки, реальные переходы, сторонние расширения, сертификаты и маршрутизация DNS или прокси. Не используйте эту предварительную сборку для чувствительных данных. Перед выпуском на реальной Windows проверьте:

1. Установку на чистую систему, отсутствие подмены системного браузера, загрузку UI и корректную высоту панели при 100/125/150% DPI.
2. Две вкладки, быстрые открытие/закрытие, возврат на главную, перетаскивание вкладок, Ctrl+Shift+T, выборочное восстановление последнего сеанса, корректное обновление адреса после редиректа.
3. Обои GIF/фото, свои иконки и значки с сайта; сохранение после перезапуска.
4. Расширение из example, переключение и удаление, отсутствие доступа расширения к интерфейсу браузера.
5. HTTPS-прокси без авторизации на контролируемом сервере, перезапуск, наблюдение запросов страницы и значков со стороны прокси. Проверить поведение при недоступном прокси и отдельно измерить, что видно сети. Не обещать отсутствие утечек.
6. Журналы посещений и загрузок, паузу и возобновление, очистку по категориям, Ctrl+F и масштаб.
7. Явный импорт тестового локального пакета из профиля Chromium, выдачу разрешений и отказ пользователя, отсутствие переноса сессии. Замерить память при одинаковых вкладках до и после запроса сна, проверить фоновые плееры, загрузки, возобновление открытой формы. Потребление ОЗУ на Windows здесь не измерялось.
8. Деинсталляцию из системных настроек и сохранение профиля.

Использованные интерфейсы: [расширения WebView2](https://learn.microsoft.com/microsoft-edge/webview2/reference/win32/icorewebview2profile7), [параметры WebView2](https://learn.microsoft.com/microsoft-edge/webview2/concepts/webview-features-flags), [распространение Runtime](https://learn.microsoft.com/microsoft-edge/webview2/concepts/distribution), [схемы прокси Chromium](https://chromium.googlesource.com/chromium/src/+/HEAD/net/docs/proxy.md).

