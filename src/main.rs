// Capot fermé en mode « écran éteint seulement » (LidAction=64 de PowerDevil) : la sortie
// son actuelle passe à 0 %, et son volume revient à l'ouverture s'il est resté à 0.
// Attend sur le bus système (UPower LidIsClosed), aucune minuterie.
// Les sorties Bluetooth ne sont touchées qu'avec --bluetooth.
use dbus::arg::{PropMap, RefArg};
use dbus::blocking::Connection;
use dbus::channel::MatchingReceiver;
use dbus::message::MatchRule;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use std::time::Duration;

const PROPS: &str = "org.freedesktop.DBus.Properties";

fn etat_file() -> PathBuf {
    let run = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(run).join("capot-son")
}

fn out(cmd: &str, args: &[&str]) -> Option<String> {
    let o = Command::new(cmd).args(args).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

fn mode_ecran_seul() -> bool {
    let home = std::env::var("HOME").unwrap_or_default();
    let rc = std::fs::read_to_string(format!("{home}/.config/powerdevilrc")).unwrap_or_default();
    let mut dans = false;
    for l in rc.lines() {
        if l.starts_with('[') {
            dans = l == "[Battery][SuspendAndShutdown]" || l == "[AC][SuspendAndShutdown]";
        } else if dans && l.trim() == "LidAction=64" {
            return true;
        }
    }
    false
}

/// Raw channel volumes of `sink` ("65536 65536"), from `pactl get-sink-volume`.
fn volumes(sink: &str) -> Option<Vec<String>> {
    let s = out("pactl", &["get-sink-volume", sink])?;
    // "Volume: front-left: 27525 /  42% / -22,6 dB,   front-right: …" (the dB may hold a comma)
    let first = s.lines().next().unwrap_or_default();
    let v: Vec<String> = first
        .split(':')
        .skip(2)
        .filter_map(|ch| ch.split_whitespace().next())
        .filter(|n| n.parse::<u32>().is_ok())
        .map(str::to_string)
        .collect();
    (!v.is_empty()).then_some(v)
}

fn fermeture(bluetooth: bool) {
    if !mode_ecran_seul() || etat_file().exists() {
        return;
    }
    // CAPOT_SON_SORTIE: a test sink instead of the current one
    let Some(sink) = std::env::var("CAPOT_SON_SORTIE").ok().or_else(|| out("pactl", &["get-default-sink"])) else { return };
    if sink.starts_with("bluez_") && !bluetooth {
        return;
    }
    let Some(v) = volumes(&sink) else { return };
    if v.iter().all(|n| n == "0") {
        return;
    }
    if std::fs::write(etat_file(), format!("{sink} {}\n", v.join(" "))).is_ok() {
        let _ = Command::new("pactl").args(["set-sink-volume", &sink, "0%"]).status();
    }
}

fn ouverture() {
    let f = etat_file();
    let Ok(s) = std::fs::read_to_string(&f) else { return };
    let _ = std::fs::remove_file(&f);
    let mut it = s.split_whitespace();
    let Some(sink) = it.next() else { return };
    let avant: Vec<&str> = it.collect();
    // Changed by hand meanwhile, or the sink is gone: leave it.
    if avant.is_empty() || !volumes(sink).is_some_and(|v| v.iter().all(|n| n == "0")) {
        return;
    }
    let mut args = vec!["set-sink-volume", sink];
    args.extend(avant);
    let _ = Command::new("pactl").args(args).status();
}

fn run(bluetooth: bool) -> Result<(), dbus::Error> {
    let bus = Connection::new_system()?;
    // 0 nothing, 1 closed, 2 opened
    let lid = Arc::new(AtomicU8::new(0));
    let rule = MatchRule::new_signal(PROPS, "PropertiesChanged")
        .with_sender("org.freedesktop.UPower")
        .with_path("/org/freedesktop/UPower");
    bus.add_match_no_cb(&rule.match_str())?;
    let l = lid.clone();
    bus.start_receive(
        rule.static_clone(),
        Box::new(move |msg, _| {
            if let Ok((_, changed)) = msg.read2::<String, PropMap>() {
                if let Some(v) = changed.get("LidIsClosed").and_then(|v| v.0.as_i64()) {
                    l.store(if v != 0 { 1 } else { 2 }, Ordering::Relaxed);
                }
            }
            true
        }),
    );
    loop {
        bus.process(Duration::from_secs(86400))?;
        match lid.swap(0, Ordering::Relaxed) {
            1 => fermeture(bluetooth),
            2 => ouverture(),
            _ => {}
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] => run(false).unwrap_or_else(|e| { eprintln!("capot-son : {e}"); std::process::exit(1) }),
        ["--bluetooth"] => run(true).unwrap_or_else(|e| { eprintln!("capot-son : {e}"); std::process::exit(1) }),
        ["fermer"] => fermeture(false),
        ["ouvrir"] => ouverture(),
        _ => {
            eprintln!("usage : capot-son [--bluetooth] | fermer | ouvrir");
            std::process::exit(2);
        }
    }
}
