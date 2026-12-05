<div align="center">

# G435 Battery Tray

**Узнай заряд Logitech G435 прямо в трее Windows. Точный процент, прогноз времени, зарядка, уведомления. EN / RU.**

![Windows](https://img.shields.io/badge/Windows-11|24H2-00a4ef?logo=windows)
![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange?logo=rust)
![License](https://img.shields.io/badge/license-MIT-green)
![Size](https://img.shields.io/badge/EXE-~700KB-blue)

**Автор: [wzxvyye](https://github.com/wzxvyye)**  
**GitHub: https://github.com/wzxvyye/G435BatteryTray**

[Скачать последнюю версию](https://github.com/wzxvyye/G435BatteryTray/releases/latest)

</div>

---

## Как узнать процент заряда наушников Logitech G435 на Windows

Стандартная Windows **не показывает** заряд батареи гарнитуры Logitech G435. Донгл не передаёт эту информацию системе.

**Решение:** программа G435 Battery Tray. Она читает напряжение аккумулятора напрямую через HID-протокол и показывает точный процент в системном трее крупными цифрами.

## Возможности

| Функция | Описание |
|---------|----------|
| Процент заряда в трее Windows | Крупные цифры, без лишних значков. Зелёный цвет при зарядке, красный при низком заряде. |
| Определение зарядки | Автоматически: программа определяет что гарнитура заряжается по росту напряжения (даже если донгл не отдаёт флаг). |
| Прогноз времени | Отдельно «до 100%» при зарядке и «хватит на N часов» на батарее. |
| Уведомление о низком заряде | Всплывающее окно с анимацией, звуком и кнопкой закрыть при ≤15%. Включается/выключается. |
| Русский / English | Переключение языка из попапа, сохраняется в настройках. |
| Подсказки | Наведите на кнопку — через 0.5 с появится пояснение. |
| Анимации | Плавный выезд попапа, панель команд выезжает слева. |
| Комбинации кнопок гарнитуры | Список: Mute, Power, Volume +/-, Play/Pause — отдельная панель. |
| Автообновление | Раз в 15 минут (настраивается). Во время звонка или игры ждёт тишины. |
| 0% CPU в простое | Память ~3 МБ. Не влияет на производительность. |
| DonationAlerts | Кнопка поддержки разработчика. |

## Кнопки попапа

| Кнопка | Действие |
|--------|----------|
| Обновить | Принудительно прочитать заряд гарнитуры сейчас. |
| Автозапуск | Добавить программу в автозагрузку Windows (реестр). |
| Команды | Открыть шпаргалку комбинаций кнопок гарнитуры. |
| Language / Язык | Переключить EN / RU. |
| Оповещ. ВКЛ/ВЫКЛ | Вкл/выкл уведомления при низком заряде. |
| Выход | Закрыть программу. |
| ♥ Поддержать | Открыть DonationAlerts для поддержки автора. |

## Как установить и запустить

1. Скачай `.exe` со страницы [Releases](https://github.com/wzxvyye/G435BatteryTray/releases/latest).
2. Запусти — в трее появится иконка с процентом заряда наушников.
3. Нажми ПКМ (правой кнопкой мыши) по иконке — откроется попап с подробной информацией.
4. Программа сама сохраняет настройки в `%LOCALAPPDATA%\g435-tray\config.txt`.

Просто скопируй `.exe` в любую папку — установка не требуется.

```
g435-tray.exe              # обычный запуск
g435-tray.exe --once       # прочитать заряд разово, вывести и выйти
g435-tray.exe --interval 5 # опрос каждые 5 минут (по умолч. 15)
g435-tray.exe --help       # справка
```

## FAQ — Часто задаваемые вопросы

<details>
<summary><b>Сколько потребляет процессор / память?</b></summary>

Практически ноль. В простое — 0% CPU. Краткий всплеск (~2-5%, длится <1 мс) при перерисовке попапа.  
Память: ~3 МБ рабочего набора.
</details>

<details>
<summary><b>Как программа определяет что гарнитура заряжается?</b></summary>

Донгл Logitech G435 не передаёт флаг «заряжается». G435 Battery Tray определяет это по устойчивому росту напряжения:  
- >=9 мВ за 3 минуты,  
- или >=6 мВ за 20 минут,  
- и т.д. для медленного роста.  
После отключения кабеля статус сбрасывается через 30 минут.
</details>

<details>
<summary><b>Прерывает ли опрос звук / микрофон?</b></summary>

Да, опрос занимает ~0.6 с — на это время звук и микрофон могут «заикаться».  
Плановый опрос откладывается если гарнитура воспроизводит аудио (макс. 30 мин).  
Принудительное «Обновить» срабатывает немедленно.
</details>

<details>
<summary><b>Как часто обновляется заряд?</b></summary>

По умолчанию каждые 15 минут. Можно изменить ключом --interval <минуты>.  
Ручное обновление — кнопка «Обновить» в попапе.
</details>

<details>
<summary><b>Как переключить язык программы?</b></summary>

Открой попап (ПКМ по иконке) -> нажми кнопку Language: EN / Язык: RU.  
Язык сохраняется в config.txt и не сбрасывается после перезапуска.
</details>

<details>
<summary><b>Как отключить уведомления о низком заряде?</b></summary>

Используй кнопку «Оповещ. ВКЛ/ВЫКЛ» в попапе.  
Даже при выключенных уведомлениях иконка и попап краснеют при ≤15%.
</details>

<details>
<summary><b>Где хранятся настройки и история замеров?</b></summary>

`%LOCALAPPDATA%\g435-tray\`  
- config.txt — язык, оповещения  
- last.txt — последний замер (процент, мВ, время), нужен для определения зарядки после перезапуска
</details>

<details>
<summary><b>G435 Battery Tray работает на Windows 10?</b></summary>

Да. На Windows 11 углы попапа скруглённые (через DWM), на Windows 10 — прямые. В остальном всё одинаково.
</details>

<details>
<summary><b>Процент заряда кажется застывшим — он настоящий?</b></summary>

Да, процент реальный, берётся из напряжения батареи по калибровочной кривой G435.  
Но он сглажен: медиана последних 3 замеров + гистерезис — чтобы цифра не прыгала 92-93 каждые 15 минут.  
Когда заряд реально меняется — цифра изменяется.
</details>

<details>
<summary><b>Как собрать программу из исходного кода?</b></summary>

```
git clone https://github.com/wzxvyye/G435BatteryTray
cd G435BatteryTray
cargo build --release
```
Готовый .exe: target/release/g435-tray.exe
</details>

---

## English — G435 Battery Percentage on Windows

Windows does not show the Logitech G435 headset battery level by default. This app reads the battery voltage directly via HID and displays the exact percentage in the system tray — no extra software needed.

### Quick Start

1. Download `.exe` from [Releases](https://github.com/wzxvyye/G435BatteryTray/releases/latest).
2. Run it — tray icon shows battery percentage.
3. Right-click for the detailed popup.

```
g435-tray.exe              # normal run
g435-tray.exe --once       # read once, print, exit
g435-tray.exe --interval 5 # poll every 5 min (default 15)
g435-tray.exe --help       # help
```

### FAQ

<details>
<summary><b>CPU / RAM usage?</b></summary>

Negligible. Idle: 0% CPU. Brief spike ~2-5% during popup paint (<1 ms).  
Memory: ~3 MB working set.
</details>

<details>
<summary><b>How does the app detect charging?</b></summary>

The G435 dongle does not report a charging flag. The app infers it from sustained voltage rise: >=9 mV in 3 min or >=6 mV in 20 min. Clears 30 min after unplugging.
</details>

<details>
<summary><b>Does polling interrupt audio?</b></summary>

Each poll takes ~0.6 s and briefly stutters audio. Scheduled polls defer while audio is active (max 30 min). Manual "Refresh" fires immediately.
</details>

<details>
<summary><b>How to switch language?</b></summary>

Right-click tray -> tap Language: EN / Язык: RU. Saved to config.txt across restarts.
</details>

<details>
<summary><b>Where are config and history stored?</b></summary>

%LOCALAPPDATA%\g435-tray\  
- config.txt — language + notifications  
- last.txt — last reading (percent, mV, timestamp)
</details>

---

## Поддержка / Support

Если программа полезна — поддержите автора: [DonationAlerts](https://www.donationalerts.com/r/wzxvyye)

Если нашли баг или есть идея — создайте [Issue](https://github.com/wzxvyye/G435BatteryTray/issues).

---

## Лицензия / License

**MIT** — see [LICENSE](LICENSE).
