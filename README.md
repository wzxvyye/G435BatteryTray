<div align="center">

# 🎧 G435 Battery Tray

🇷🇺 **Русский** · 🇺🇸 **English**

Трей-индикатор заряда для Logitech G435 (LIGHTSPEED) на Windows.  
Показывает процент крупными цифрами, открывает тёмный попап по правому клику, определяет зарядку, умеет уведомлять о низком заряде.

![Windows](https://img.shields.io/badge/Windows-11%20|%2024H2-00a4ef?logo=windows) 
![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange?logo=rust) 
![License](https://img.shields.io/badge/license-MIT-green) 
![Size](https://img.shields.io/badge/EXE-~700 KB-blue)

[⬇️ Скачать последний Release](https://github.com/wzxvyye/g435-battery-tray/releases/latest)

</div>

---

## 🇷🇺 Русский

### ✨ Возможности

| Функция | Описание |
|---------|----------|
| 🔢 **Цифры в трее** | Процент жирным шрифтом, без значков. Зелёный при зарядке, красный при низком заряде. |
| 🟢 **Зарядка** | Автоматическое определение по росту напряжения (даже если донгл не отдаёт флаг). |
| 🔴 **Низкий заряд** | Подсветка красным + всплывающее уведомление с анимацией, звуком и кнопкой закрыть. |
| 🕐 **Прогноз** | Отдельная строка «до 100% …» при зарядке и «хватит на …» при работе от батареи. |
| 🗣️ **Русский / English** | Переключение из попапа, сохраняется в конфиге. |
| 🖱️ **Подсказки** | Наведите курсор на кнопку — через 0.5 с появится пояснение. |
| 🎬 **Анимации** | Плавный выезд попапа снизу, панель команд — слева, цвет кнопок плавно меняется. |
| 🎛️ **Команды** | Список комбинаций кнопок гарнитуры (Mute, Power, Vol…) — отдельная панель слева. |
| 🕒 **Автообновление** | Раз в 15 минут (настраивается `--interval`). Во время звонка ждёт тишины. |
| 💾 **0% CPU** | В простое процессор не нагружает. Память ~3 МБ. |

### ⚙️ Кнопки попапа

| Кнопка | Что делает |
|--------|-----------|
| 🔄 **Обновить** | Принудительно прочитать заряд прямо сейчас. |
| ⚡ **Автозапуск** | Запускать с Windows (создаёт ключ в реестре). |
| 📋 **Команды** | Открыть/закрыть панель с комбинациями кнопок гарнитуры. |
| 🌐 **Language / Язык** | Переключить EN ↔ RU. |
| 🔔 **Оповещ. ВКЛ/ВЫКЛ** | Включить/выключить уведомления при низком заряде (≤15%). |
| ✕ **Выход** | Закрыть программу. |

### 🚀 Как пользоваться

1. Скачайте `.exe` со страницы [Releases](https://github.com/wzxvyye/g435-battery-tray/releases/latest).
2. Запустите — в системном трее появится значок с процентом.
3. **ПКМ** (правый клик) по иконке — откроется попап.

> Настройки хранятся в `%LOCALAPPDATA%\g435-tray\config.txt`.  
> Переносить просто — скопируйте `.exe` в любую папку.

```bash
g435-tray.exe              # обычный запуск
g435-tray.exe --once       # прочитать и вывести, затем завершиться
g435-tray.exe --interval 5 # опрос каждые 5 минут (по умолч. 15)
g435-tray.exe --help       # справка
```

### ❓ FAQ

<details>
<summary><b>📊 Сколько потребляет процессор / память?</b></summary>

**Практически ноль.** В простое — 0 % CPU.  
Краткий всплеск (~2–5 %, длится <1 мс) только при перерисовке попапа.  
Память: **~3 МБ** рабочего набора.
</details>

<details>
<summary><b>🔌 Как понять что гарнитура заряжается?</b></summary>

Донгл G435 **не передаёт** флаг «заряжается». Программа определяет зарядку по **устойчивому росту напряжения**:  
— ≥ 9 мВ за 3 мин,  
— или ≥ 6 мВ за 20 мин,  
— и так далее для медленного роста.

После отсоединения кабеля состояние сбрасывается через 30 мин.
</details>

<details>
<summary><b>🎮 Прерывает ли опрос звук / микрофон?</b></summary>

Да, каждый опрос длится ~0.6 с, и на это время звук/микрофон «заикаются».  
Программа **откладывает** плановый опрос пока гарнитура воспроизводит аудио (макс. 30 мин).  
Принудительное «Обновить» срабатывает немедленно.
</details>

<details>
<summary><b>🔁 Как часто обновляется заряд?</b></summary>

Каждые **15 минут** по умолчанию. Можно изменить ключом `--interval <минуты>`.  
Ручное обновление — кнопка **Обновить** в попапе.
</details>

<details>
<summary><b>🌐 Как переключить язык?</b></summary>

Откройте попап (ПКМ по иконке) → кнопка **Language: EN** / **Язык: RU**.  
Сохраняется в `config.txt`, после перезапуска не сбрасывается.
</details>

<details>
<summary><b>🔔 Как отключить уведомления о низком заряде?</b></summary>

Кнопка **Оповещ. ВКЛ/ВЫКЛ** в попапе.  
Даже выключенные уведомления не мешают — иконка и попап всё равно краснеют при ≤15 %.
</details>

<details>
<summary><b>📁 Где лежит конфиг и история?</b></summary>

`%LOCALAPPDATA%\g435-tray\`  
— `config.txt` — язык, оповещения.  
— `last.txt` — последний замер (процент, мВ, время). Нужен для определения зарядки после перезапуска.
</details>

<details>
<summary><b>⚙️ Как собрать из исходников?</b></summary>

```bash
git clone https://github.com/wzxvyye/g435-battery-tray
cd g435-battery-tray
cargo build --release
```
Готовый `.exe` будет в `target/release/g435-tray.exe`.
</details>

<details>
<summary><b>🪟 Скруглённые углы?</b></summary>

На Windows 11 — да, через DWM (`DWMWCP_ROUND`).  
На Windows 10 углы будут прямыми — это нормально.
</details>

<details>
<summary><b>💯 Процент не меняется — он настоящий?</b></summary>

Процент **реальный**, берётся из напряжения батареи по калибровочной кривой G435.  
Но он сглаживается: программа не дёргается при каждом mV — используется медиана последних 3 замеров + гистерезис.  
Так цифра не прыгает 92 ↔ 93 каждые 15 минут.  
Если заряд реально меняется — цифра изменится.
</details>

---

## 🇺🇸 English

### ✨ Features

| Feature | Description |
|---------|-------------|
| 🔢 **Tray digits** | Bold percentage, no icons. Green while charging, red when low. |
| 🟢 **Charging** | Detected from voltage rise (the dongle has no charge flag). |
| 🔴 **Low battery** | Highlight + animated toast with sound and close button. |
| 🕐 **Estimates** | Separate lines for "to 100% …" (charging) and "… left" (battery). |
| 🗣️ **EN / RU** | Switch from the popup, persisted in config. |
| 🖱️ **Tooltips** | Hover a button for 0.5 s to see what it does. |
| 🎬 **Animations** | Popup slides up, commands slide left, buttons fade on hover. |
| 🎛️ **Commands** | Headset button cheat-sheet in a separate side panel. |
| 🕒 **Auto‑poll** | Every 15 minutes. Waits while audio is active. |
| 💾 **0% CPU** | Idle CPU: 0 %. Memory: ~3 MB. |

### 🚀 Usage

1. Download `.exe` from [Releases](https://github.com/wzxvyye/g435-battery-tray/releases/latest).
2. Run it — tray icon appears with the percentage.
3. **Right-click** the icon → popup opens.

```bash
g435-tray.exe              # normal run
g435-tray.exe --once       # read once, print, exit
g435-tray.exe --interval 5 # poll every 5 min (default 15)
g435-tray.exe --help       # help
```

### ❓ FAQ

<details>
<summary><b>📊 CPU / RAM usage?</b></summary>

**Negligible.** Idle: 0 % CPU. Brief spike ~2–5 % during popup paint (<1 ms).  
Memory: **~3 MB** working set.
</details>

<details>
<summary><b>🔌 How does the app know the headset is charging?</b></summary>

The G435 dongle **does not report** a charging flag. The app infers it from a **sustained voltage rise**:  
— ≥ 9 mV in 3 min,  
— ≥ 6 mV in 20 min, etc.

After the cable is removed the charging state clears in 30 min.
</details>

<details>
<summary><b>🎮 Does polling interrupt audio / mic?</b></summary>

Each poll takes ~0.6 s and briefly stutters audio. Scheduled polls **defer** while the headset is playing sound (max 30 min). Manual "Refresh" fires immediately.
</details>

<details>
<summary><b>🔄 Update interval?</b></summary>

Every **15 minutes** by default. Use `--interval <minutes>`.  
Manual refresh: tap **Refresh** in the popup.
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
<summary><b>📁 Config and history location?</b></summary>

`%LOCALAPPDATA%\g435-tray\`  
— `config.txt` — language + notification preference.  
— `last.txt` — last reading (percent, mV, timestamp).
</details>

<details>
<summary><b>⚙️ Build from source</b></summary>

```bash
git clone https://github.com/wzxvyye/g435-battery-tray
cd g435-battery-tray
cargo build --release
```
Output: `target/release/g435-tray.exe`.
</details>

<details>
<summary><b>🪟 Rounded corners?</b></summary>

Windows 11: yes, via DWM (`DWMWCP_ROUND`).  
Windows 10: sharp corners — normal.
</details>

<details>
<summary><b>💯 The percentage seems stuck — is it real?</b></summary>

The percentage **is real**, derived from the battery voltage curve.  
But it's smoothed: median of last 3 reads + hysteresis — so it doesn't flicker 92 ↔ 93 between polls.  
When charge actually changes, the number follows.
</details>

---

## ⚖️ License

**MIT** — see [LICENSE](LICENSE).

