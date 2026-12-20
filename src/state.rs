// State of use of Cinema, in its own folder ~/.local/state/filigrane/fili-video/: `ui` (small choices of the interface, `key=value`
// lines: volume, window buttons, height of the Debug panel) and `positions` (where each video stopped, so that it starts there
// again: `seconds<TAB>when<TAB>path` lines, the most recent first, at most KEEP of them).
use std::fmt::Write as _;
use std::path::PathBuf;

const KEEP: usize = 500;

pub fn dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(std::env::var("XDG_STATE_HOME").unwrap_or_else(|_| format!("{home}/.local/state"))).join("filigrane/fili-video")
}

/// The state folder of Filigrane itself (light or dark, accent): written by fili-theme
pub fn filigrane_dir() -> PathBuf {
    dir().parent().map(PathBuf::from).unwrap_or_default()
}

fn write(name: &str, text: &str) {
    let _ = std::fs::create_dir_all(dir());
    let path = dir().join(name);
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(tmp, path);
    }
}

// ---- ui: `key=value` lines ----------------------------------------------------------------------------------------

pub fn ui_get(text: &str, key: &str) -> String {
    text.lines().find_map(|l| l.split_once('=').filter(|(k, _)| *k == key).map(|(_, v)| v.trim().to_string())).unwrap_or_default()
}

/// The same text with the key set (or removed when the value is empty)
pub fn ui_set(text: &str, key: &str, value: &str) -> String {
    let clean = |s: &str| s.replace(['\n', '\r'], " ");
    let (key, value) = (clean(key).replace('=', "-"), clean(value));
    let mut lines: Vec<String> =
        text.lines().filter(|l| l.split_once('=').is_none_or(|(k, _)| k != key)).map(String::from).collect();
    if !value.trim().is_empty() {
        lines.push(format!("{key}={}", value.trim()));
    }
    lines.sort();
    if lines.is_empty() { String::new() } else { lines.join("\n") + "\n" }
}

pub fn ui(key: &str) -> String {
    ui_get(&std::fs::read_to_string(dir().join("ui")).unwrap_or_default(), key)
}

pub fn set_ui(key: &str, value: &str) {
    let text = ui_set(&std::fs::read_to_string(dir().join("ui")).unwrap_or_default(), key, value);
    write("ui", &text);
}

// ---- positions ----------------------------------------------------------------------------------------------------

fn parse(text: &str) -> Vec<(f64, u64, String)> {
    text.lines()
        .filter_map(|l| {
            let mut it = l.splitn(3, '\t');
            Some((it.next()?.parse().ok()?, it.next()?.parse().ok()?, it.next()?.to_string()))
        })
        .collect()
}

/// Where the video stopped last time, if it was remembered
pub fn position_in(text: &str, path: &str) -> Option<f64> {
    parse(text).into_iter().find(|(_, _, p)| p == path).map(|(s, _, _)| s)
}

/// The list with this video moved first at `seconds`, or taken out when `seconds` is None (watched to the end, or seen from
/// the start)
pub fn with_position(text: &str, path: &str, seconds: Option<f64>, now: u64) -> String {
    let mut list: Vec<(f64, u64, String)> = parse(text).into_iter().filter(|(_, _, p)| p != path).collect();
    if let Some(s) = seconds {
        list.insert(0, (s, now, path.replace(['\n', '\t'], " ")));
    }
    list.truncate(KEEP);
    list.iter().fold(String::new(), |mut out, (s, t, p)| {
        let _ = writeln!(out, "{s:.1}\t{t}\t{p}");
        out
    })
}

pub fn position(path: &str) -> Option<f64> {
    position_in(&std::fs::read_to_string(dir().join("positions")).unwrap_or_default(), path)
}

pub fn remember(path: &str, seconds: Option<f64>) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let text = with_position(&std::fs::read_to_string(dir().join("positions")).unwrap_or_default(), path, seconds, now);
    write("positions", &text);
}

/// The videos stopped on the way, most recent first: (path, seconds)
pub fn recent_in(text: &str, n: usize) -> Vec<(String, f64)> {
    parse(text).into_iter().map(|(s, _, p)| (p, s)).take(n).collect()
}

pub fn recent(n: usize) -> Vec<(String, f64)> {
    recent_in(&std::fs::read_to_string(dir().join("positions")).unwrap_or_default(), n * 3)
        .into_iter()
        .filter(|(p, _)| p.contains("://") || std::path::Path::new(p).is_file())
        .take(n)
        .collect()
}

/// What to remember of a video stopped at `pos` of `duration`: nothing near its start or its end (it starts from the
/// beginning next time), else the position a little before, so that the scene is recognised
pub fn worth_keeping(pos: f64, duration: f64) -> Option<f64> {
    if pos < 10.0 || (duration > 0.0 && duration - pos < 15.0) || (duration > 0.0 && pos / duration > 0.97) {
        None
    } else {
        Some((pos - 2.0).max(0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_are_kept_most_recent_first() {
        let t = with_position("", "/a.mkv", Some(12.0), 1);
        let t = with_position(&t, "/b.mkv", Some(30.5), 2);
        let t = with_position(&t, "/a.mkv", Some(40.0), 3);
        assert_eq!(t, "40.0\t3\t/a.mkv\n30.5\t2\t/b.mkv\n");
        assert_eq!(position_in(&t, "/b.mkv"), Some(30.5));
        assert_eq!(position_in(&t, "/c.mkv"), None);
        assert_eq!(recent_in(&t, 1), vec![("/a.mkv".to_string(), 40.0)]);
        let t = with_position(&t, "/a.mkv", None, 4);
        assert_eq!(t, "30.5\t2\t/b.mkv\n");
    }

    #[test]
    fn a_path_with_a_tab_stays_one_line() {
        let t = with_position("", "/x\ty.mkv", Some(20.0), 1);
        assert_eq!(t.lines().count(), 1);
    }

    #[test]
    fn the_start_and_the_end_are_not_remembered() {
        assert_eq!(worth_keeping(5.0, 600.0), None);
        assert_eq!(worth_keeping(590.0, 600.0), None);
        assert_eq!(worth_keeping(100.0, 600.0), Some(98.0));
        assert_eq!(worth_keeping(100.0, 0.0), Some(98.0));
    }

    #[test]
    fn ui_lines() {
        let t = ui_set("", "volume", "80");
        let t = ui_set(&t, "mute", "1");
        assert_eq!(ui_get(&t, "volume"), "80");
        assert_eq!(ui_set(&t, "mute", ""), "volume=80\n");
    }
}
