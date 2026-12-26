mod bridge;
mod hid;
mod pad;
mod shared;
mod win;
use bridge::Bridge;
use hid::Pad;
use pad::{Mode, Profile};
use shared::State;
use std::io;
use std::thread::sleep;
use std::time::{Duration, Instant};

fn wait_pad(max: u64) -> io::Result<Pad> {
    let start = Instant::now();
    loop {
        if let Some(p) = Pad::open()? {
            p.read()?;
            println!("DualSense · {}", if p.bt { "Bluetooth" } else { "USB" });
            return Ok(p);
        }
        if start.elapsed().as_secs() >= max || win::stopping() {
            return Err(io::Error::other(
                "Connect DualSense via USB or press PS. / DualSense не подключён. Нажмите PS или подключите USB.",
            ));
        }
        if start.elapsed().as_millis() < 400 {
            println!("Connect DualSense via USB or press PS. / Ожидание DualSense. Нажмите PS или подключите USB.")
        }
        sleep(Duration::from_millis(450))
    }
}
fn test(seconds: u64) -> io::Result<()> {
    let mut p = wait_pad(2)?;
    let mut ok = true;
    for mode in [
        Mode::Bow,
        Mode::Pistol,
        Mode::Shotgun,
        Mode::Rifle,
        Mode::Free,
    ] {
        if win::stopping() {
            break;
        }
        if mode == Mode::Free {
            p.reset()?
        } else {
            p.send(mode, None)?
        }
        println!("{} · нажмите L2 и R2", mode.label());
        let start = Instant::now();
        let mut feedback = 255;
        let mut n = 0;
        let (mut l, mut r) = (0, 0);
        let ms = if mode == Mode::Free {
            300
        } else {
            seconds * 1000
        };
        while start.elapsed().as_millis() < ms as u128 && !win::stopping() {
            let (s, _, f) = p.read()?;
            n += 1;
            l = l.max(s.lt);
            r = r.max(s.rt);
            feedback = f;
        }
        println!(
            "Ответ {feedback:02X} · ожидается {:02X} · {n} отчётов · L2 {l} R2 {r}",
            mode.code()
        );
        ok &= feedback == mode.code();
    }
    if !ok {
        return Err(io::Error::other("Не все режимы подтверждены контроллером"));
    }
    Ok(())
}

fn play(launch: bool, direct: bool, plain: bool, diagnose: bool) -> io::Result<()> {
    let mut device = Some(wait_pad(if diagnose { 2 } else { 90 })?);
    let bridge = if direct { None } else { Some(Bridge::new()?) };
    if let Some(b) = &bridge {
        println!(
            "Virtual DS4 connected. / DualShock 4 подключён. Канал вибрации — {}",
            if b.motors().is_some() {
                "активен"
            } else {
                "нет"
            }
        );
    } else {
        println!("Effects only. / Только адаптивные курки. Кнопки обрабатывает игра.")
    }
    let start = Instant::now();
    let mut running = win::game_running();
    if launch && !running {
        win::launch()?
    }
    println!("Shadow of the Tomb Raider · Ctrl+C для выхода\nAim L2 · ↑ bow · ↓ pistol · ← shotgun · → rifle\nПрицел L2 · ↑ лук · ↓ пистолет · ← дробовик · → винтовка");
    let mut profile = Profile::default();
    let mut last_input = None;
    let mut last_output = None;
    let mut refresh = start;
    let mut focus_check = None;
    let mut process_check = start;
    let mut focused = false;
    let mut last_send = start;
    let mut frames = 0u64;
    let mut last_effect = 0xff;
    let mut last_state = State::default();
    let mut retries = 0;
    while !win::stopping() {
        if diagnose && start.elapsed().as_secs() >= 6 {
            break;
        }
        if process_check.elapsed().as_millis() >= 900 {
            let alive = win::game_running();
            if running && !alive {
                break;
            }
            if !alive && start.elapsed().as_secs() > 180 {
                return Err(io::Error::other("Game not running. / Игра не запущена"));
            }
            running = alive;
            process_check = Instant::now()
        }
        if focus_check.is_none_or(|t: Instant| t.elapsed().as_millis() >= 35) {
            let next = win::foreground();
            if next != focused {
                focused = next;
                if focused {
                    println!("Shadow активна")
                } else {
                    println!("Окно неактивно · ввод приостановлен");
                    if let Some(b) = &bridge {
                        b.update(State::default())?
                    }
                    if let Some(p) = &mut device {
                        p.reset()?
                    }
                    last_output = None;
                    last_input = None;
                    profile.step(State::default());
                }
            }
            focus_check = Some(Instant::now())
        }
        if device.is_none() {
            if let Ok(Some(p)) = Pad::open() {
                device = Some(p);
                println!("DualSense подключён повторно")
            } else {
                sleep(Duration::from_millis(380));
                continue;
            }
        }
        let p = device.as_mut().unwrap();
        let (input, _, feedback) = match p.read() {
            Ok(data) => data,
            Err(e) => {
                eprintln!("Связь с DualSense потеряна · {e}");
                if let Some(b) = &bridge {
                    b.update(State::default())?
                }
                last_output = None;
                last_input = None;
                device = None;
                profile.step(State::default());
                sleep(Duration::from_millis(400));
                continue;
            }
        };
        frames += 1;
        last_effect = feedback;
        if !focused {
            continue;
        }
        let state = if diagnose { State::default() } else { input };
        last_state = state;
        if let Some(b) = &bridge {
            if last_input != Some(state) || last_send.elapsed().as_millis() >= 8 {
                b.update(state)?;
                last_input = Some(state);
                last_send = Instant::now()
            }
        }
        let prev = profile.selected;
        let mode = if plain || diagnose {
            Mode::Free
        } else {
            profile.step(state)
        };
        if prev != profile.selected {
            println!("R2 · {}", profile.selected.label())
        }
        let motors = bridge.as_ref().and_then(Bridge::motors);
        let desired = (mode, motors);
        if last_output != Some(desired) || refresh.elapsed().as_secs() >= 2 {
            if let Err(e) = p.send(mode, motors) {
                retries += 1;
                if retries <= 3 {
                    eprintln!("Обратная связь · {e}")
                }
            } else {
                retries = 0
            }
            last_output = Some(desired);
            refresh = Instant::now()
        }
    }
    if let Some(b) = &bridge {
        b.update(State::default())?
    }
    if let Some(p) = &mut device {
        if focused {
            p.reset()?
        }
    }
    if diagnose {
        println!(
            "Отчётов {frames} · фокус {focused} · курки {last_effect:02X} · нейтраль {}",
            last_state == State::default()
        )
    }
    Ok(())
}
fn run(cmd: &str) -> io::Result<()> {
    win::init()?;
    match cmd {
        "1" | "--play" => play(true, false, false, false),
        "2" | "--wait" => play(false, false, false, false),
        "3" | "--test" => test(4),
        "4" | "--plain" => play(true, false, true, false),
        "5" | "--direct" => play(true, true, false, false),
        "6" | "--reset" => wait_pad(2)?.reset(),
        "--probe" => test(1),
        "--check" => play(false, false, false, true),
        _ => Ok(()),
    }
}
fn main() {
    let arg = std::env::args().nth(1);
    let interactive = arg.is_none() || arg.as_deref() == Some("--menu");
    let mut cmd = arg.unwrap_or_else(|| "--play".into());
    let menu="TombPad  ·  Epic Games\n\n  1  Play / Играть\n  2  Wait for game / Ждать игру\n  3  Test triggers / Проверка курков\n  4  No resistance / Без сопротивления\n  5  Effects only / Только эффекты\n  6  Reset / Сброс курков\n  0  Exit / Выход";
    if cmd == "--help" {
        println!("{menu}\n--menu");
        return;
    }
    if cmd == "--menu" {
        println!("{menu}");
        cmd.clear();
        let _ = io::stdin().read_line(&mut cmd);
    }
    let result = run(cmd.trim());
    win::done();
    if let Err(ref err) = result {
        eprintln!("{err}");
        if interactive && err.to_string().contains("ViGEmBus unavailable") {
            println!("Open the official page for the retired ViGEmBus driver? [y/N]\nОткрыть страницу драйвера ViGEmBus? Поддержка прекращена. [д/Н]");
            let mut answer = String::new();
            let _ = io::stdin().read_line(&mut answer);
            if matches!(
                answer.trim().to_lowercase().as_str(),
                "y" | "yes" | "д" | "да"
            ) {
                if let Err(error) = win::open_driver_page() {
                    eprintln!("{error}")
                }
            }
        }
    }
    if interactive && (result.is_err() || matches!(cmd.trim(), "3" | "6")) {
        println!("Press Enter to close. / Нажмите Enter для выхода.");
        let _ = io::stdin().read_line(&mut String::new());
    }
    if result.is_err() {
        std::process::exit(1)
    }
}
