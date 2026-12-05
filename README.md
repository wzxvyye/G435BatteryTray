<div align="center">

<img src="docs/screenshot.png" alt="g435-tray-ru screenshot" width="480"/>

# 🎧 G435 Battery Tray <sub>g435-tray-ru</sub>

🇷🇺 / 🇺🇸 **Русский** · **English** — полноценный трей-индикатор заряда для Logitech G435 (LIGHTSPEED) на Windows.

![Windows](https://img.shields.io/badge/Windows-11%20|%2024H2-00a4ef?logo=windows) 
![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange?logo=rust) 
![License](https://img.shields.io/badge/license-MIT-green) 
![Size](https://img.shields.io/badge/EXE-~700 KB-blue)

</div>

---

## 🇷🇺 Русский

**G435 Battery Tray** — трей-иконка для Windows, показывающая процент заряда гарнитуры Logitech G435 в виде крупных цифр.  
При правом клике открывается стильный тёмный попап с подробной информацией и кнопками.  
Не требует установки, потребляет почти ноль ресурсов.

### 📸 Скриншоты

| Попап | Команды (панель слева) | Уведомление |
|-------|------------------------|-------------|
| ![popup](docs/screenshot.png) | ![commands](docs/screenshot.png) | ![toast](docs/screenshot.png) |

### ✨ Возможности

| Функция | Описание |
|---------|----------|
| 🔢 **Цифры в трее** | Процент жирным шрифтом, без значков. Зелёный при зарядке, красный при низком заряде. |
| 🟢 **Зарядка** | Автоматическое определение по росту напряжения (даже если донгл не отдаёт флаг) — через 3–5 мин после подключения. |
| 🔴 **Низкий заряд** | Подсветка красным + всплывающее уведомление с анимацией, звуком и кнопкой закрыть (`×`). |
| 🕐 **Прогноз** | Отдельная строка «до 100% …» при зарядке и «хватит на …» при работе от батареи. |
| 🗣️ **Русский / English** | Переключение из попапа, сохраняется в конфиге. |
| 🖱️ **Подсказки** | Подержите курсор на кнопке 0.5 с — появится пояснение что она делает. |
| 🎬 **Анимации** | Плавный выезд попапа снизу, панель команд — слева, цвет кнопок плавно меняется. |
| 🎛️ **Команды** | Список комбинаций кнопок гарнитуры (Mute, Power, Vol…) — отдельная панель слева. |
| 🕒 **Автообновление** | Раз в 15 минут (настраивается `--interval`). Во время игры/звонка ждёт тишины. |

### ⚙️ Кнопки попапа

| Кнопка | Что делает |
|--------|-----------|
| 🔄 **Обновить** | Принудительно прочитать заряд прямо сейчас. |
| ⚡ **Автозапуск** | Запускать с Windows (создаёт/удаляет ключ в реестре). |
| 📋 **Команды** | Открыть/закрыть панель с комбинациями кнопок гарнитуры. |
| 🌐 **Language / Язык** | Переключить EN ↔ RU. |
| 🔔 **Оповещ. ВКЛ/ВЫКЛ** | Включить/выключить уведомления при низком заряде (≤15%). |
| ✕ **Выход** | Закрыть программу. |

### 🚀 Как пользоваться

1. **Скачайте** готовый `.exe` со страницы [Releases](../../releases).
2. **Запустите** — в системном трее появится значок с процентом.
3. **ПКМ** (правый клик) по иконке — откроется попап.
4. Для переноса просто скопируйте `.exe` в любую папку.

> 🔁 Программа сама сохраняет настройки (`%LOCALAPPDATA%\g435-tray\config.txt`) и историю замеров.

#### Параметры командной строки

```bash
g435-tray-ru.exe              # обычный запуск
g435-tray-ru.exe --once       # прочитать и вывести, затем завершиться
g435-tray-ru.exe --interval 5 # опрос каждые 5 минут (по умолч. 15)
g435-tray-ru.exe --help       # справка
```

### ❓ Часто задаваемые вопросы (FAQ)

<details>
<summary><b>📊 Сколько потребляет процессор / память?</b></summary>

**Пренебрежимо мало.** В простое (99% времени) процессор 0 %.  
Краткий всплеск ~2–5 % при перерисовке попапа (длится <1 мс).  
Память: **~3 МБ** рабочего набора.  
*Замерено на Ryzen 5 5600, 16 ГБ DDR4, Windows 11 24H2.*
</details>

<details>
<summary><b>🔌 Как понять что гарнитура заряжается?</b></summary>

Донгл G435 **не передаёт** флаг «заряжается». Программа определяет зарядку по **устойчивому росту напряжения** на аккумуляторе:  
— Если за 3 мин напряжение поднялось на ≥9 мВ — зелёный.  
— Или за 20 мин на ≥6 мВ — тоже зелёный.  

Это надёжнее, чем полагаться на аппаратный флаг, которого нет. После отсоединения кабеля состояние сбрасывается через 30 мин.
</details>

<details>
<summary><b>🎮 Прерывает ли опрос звук / микрофон?</b></summary>

Да, опрос занимает ~0.6 сек и на это время звук/микрофон «заикаются».  
Программа **откладывает** плановый опрос, если гарнитура воспроизводит аудио (проверка тишины на дефолтном устройстве). Максимальное откладывание — 30 мин.  
Принудительное «Обновить» срабатывает немедленно.
</details>

<details>
<summary><b>🔁 Как часто обновляется заряд?</b></summary>

По умолчанию каждые **15 минут**. Можно изменить ключом `--interval <минуты>`.  
Плановый опрос пропускается, если гарнитура занята аудио (см. выше).  
Ручное обновление — кнопка «Обновить» или нажать на иконку другое приложение… (иконка не переключает, только попап).
</details>

<details>
<summary><b>🌐 Как переключить язык?</b></summary>

Откройте попап (ПКМ по иконке) → кнопка **Language: EN** / **Язык: RU**. Язык сохраняется в `config.txt` и подхватывается после перезапуска.
</details>

<details>
<summary><b>🔔 Где настройки уведомлений?</b></summary>

Кнопка **Оповещ. ВКЛ/ВЫКЛ** в попапе. Состояние сохраняется в `config.txt`.  
При выключенных уведомлениях иконка и попап всё равно краснеют при низком заряде — не появляется только всплывающее окно и звук.
</details>

<details>
<summary><b>📁 Где лежит конфиг и история?</b></summary>

`%LOCALAPPDATA%\g435-tray\`  
— `config.txt` — язык и оповещения.  
— `last.txt` — последний замер (процент, мВ, время). Используется для обнаружения зарядки после перезапуска.
</details>

<details>
<summary><b>⚙️ Как собрать из исходников?</b></summary>

Нужен Rust 1.80+ и MinGW‑toolchain (GNU ABI).  
```bash
git clone https://github.com/wzxvyye/g435-tray-ru
cd g435-tray-ru
cargo build --release
```
Исполняемый файл: `target/release/g435-tray.exe`.  
Под Windows требуется `mingw64/bin` в `PATH`.
</details>

<details>
<summary><b>🪟 Почему окно имеет скруглённые углы?</b></summary>

Используется API Windows 11: `DWMWA_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND`.  
На Windows 10 углы будут прямыми — это нормально.
</details>

---

## 🇺🇸 English

**G435 Battery Tray** is a lightweight Windows tray utility for the Logitech G435 (LIGHTSPEED) headset.  
It shows the battery percentage as large digits in the system tray, and a custom dark popup on right-click.

### ✨ Features

| Feature | Description |
|---------|-------------|
| 🔢 **Tray digits** | Bold percentage, no icons. Turns green while charging, red when low. |
| 🟢 **Charging** | Detected from voltage rise (the dongle has no charge flag) — ~3–5 min after plugging in. |
| 🔴 **Low battery** | Red highlight + animated toast notification with sound and close button. |
| 🕐 **Estimates** | Separate lines: “to 100% …” while charging, “… left” on battery. |
| 🗣️ **EN / RU** | Switch from the popup, persisted in config. |
| 🖱️ **Tooltips** | Hover a button for 0.5 s to see what it does. |
| 🎬 **Animations** | Popup slides up, commands slide left, buttons fade on hover. |
| 🎛️ **Commands** | Headset button cheat-sheet in a separate side panel. |
| 🕒 **Auto‑poll** | Every 15 minutes (adjustable). Waits while audio is active. |

### 🚀 Usage

1. **Download** the `.exe` from [Releases](../../releases).
2. **Run it** — the tray icon appears immediately.
3. **Right-click** the tray icon → popup opens.

#### CLI flags

```bash
g435-tray-ru.exe              # normal run
g435-tray-ru.exe --once       # read once, print, exit
g435-tray-ru.exe --interval 5 # poll every 5 min (default 15)
g435-tray-ru.exe --help       # help text
```

### ❓ FAQ

<details>
<summary><b>📊 CPU / RAM usage?</b></summary>

**Negligible.** Idle CPU: 0 %. Brief spike ~2–5 % during popup paint (~1 ms).  
Memory: **~3 MB** working set.  
*Measured on Ryzen 5 5600, 16 GB DDR4, Windows 11 24H2.*
</details>

<details>
<summary><b>🔌 How does the app know the headset is charging?</b></summary>

The G435 dongle **does not report** a charging flag. The app infers it from a **sustained voltage rise**:  
— ≥ 9 mV in 3 min, or  
— ≥ 6 mV in 20 min, etc.  

After the cable is removed the charging state clears in 30 min.
</details>

<details>
<summary><b>🎮 Does polling interrupt audio / mic?</b></summary>

Yes, each poll takes ~0.6 s and briefly stutters the audio and mic.  
Scheduled polls **defer** while the headset is playing sound (silence check on the default playback device). Max deferral: 30 min.  
Manual “Refresh” always fires immediately.
</details>

<details>
<summary><b>🔄 How often does the battery update?</b></summary>

By default every **15 minutes**. Use `--interval <minutes>` to change.  
Scheduled polls skip while audio is active.  
Manual: click “Refresh” in the popup.
</details>

<details>
<summary><b>🌐 How to switch the language?</b></summary>

Open the popup (right-click tray) → tap **Language: EN** / **Язык: RU**.  
Saved to `config.txt`, persists across restarts.
</details>

<details>
<summary><b>🔔 How to toggle low‑battery notifications?</b></summary>

Use the **Low alert: ON / OFF** button in the popup.  
Even when off, the tray icon and popup still turn red at ≤15 %.
</details>

<details>
<summary><b>📁 Where are config and history stored?</b></summary>

`%LOCALAPPDATA%\g435-tray\`  
— `config.txt` — language + notification preference.  
— `last.txt` — last reading (percent, mV, timestamp). Used for charging detection across restarts.
</details>

<details>
<summary><b>⚙️ Build from source</b></summary>

Requires Rust 1.80+ and a MinGW toolchain.  
```bash
git clone https://github.com/wzxvyye/g435-tray-ru
cd g435-tray-ru
cargo build --release
```
Output: `target/release/g435-tray.exe`.
</details>

<details>
<summary><b>🪟 Rounded corners on the popup?</b></summary>

Uses Windows 11 DWM (`DWMWA_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND`).  
On Windows 10 corners will be sharp — no issue.
</details>

---

## ⚖️ License

**MIT** — see [LICENSE](LICENSE).

Based on [deddroid/logitech-g435-battery](https://github.com/deddroid/logitech-g435-battery) (v0.2.3).  
Heavily rewritten: custom Windows popup, EN/RU localization, animations, charging detection, low-battery toast, and many UI refinements.
