use std::env;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::Duration;

const POLL_MS: u64 = 100;
const HIDE_TIMEOUT_MS: u64 = 500;

const SHOW_HEIGHT: i32 = 10;
const ASHELL_NAMESPACE: &str = "ashell";

static mut VISIBLE: bool = false;

#[derive(Clone, Copy, Debug)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Rect {
    fn contains(self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

fn command_socket_path() -> Result<PathBuf, String> {
    let runtime_dir =
        env::var("XDG_RUNTIME_DIR").map_err(|_| "XDG_RUNTIME_DIR is not set".to_string())?;
    let his = env::var("HYPRLAND_INSTANCE_SIGNATURE")
        .map_err(|_| "HYPRLAND_INSTANCE_SIGNATURE is not set".to_string())?;
    Ok(PathBuf::from(runtime_dir)
        .join("hypr")
        .join(his)
        .join(".socket.sock"))
}

fn query_ipc(sock_path: &PathBuf, cmd: &str) -> Result<String, String> {
    let mut stream = UnixStream::connect(sock_path).map_err(|e| format!("connect failed: {e}"))?;
    stream
        .write_all(cmd.as_bytes())
        .map_err(|e| format!("write failed: {e}"))?;
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .map_err(|e| format!("read failed: {e}"))?;
    Ok(response)
}

fn query_cursor(sock_path: &PathBuf) -> Result<(i32, i32), String> {
    let resp = query_ipc(sock_path, "cursorpos")?;
    let mut parts = resp.split(',');
    let x = parts
        .next()
        .ok_or("missing x")?
        .trim()
        .parse::<i32>()
        .map_err(|e| e.to_string())?;
    let y = parts
        .next()
        .ok_or("missing y")?
        .trim()
        .parse::<i32>()
        .map_err(|e| e.to_string())?;
    Ok((x, y))
}

fn query_bar_rects(sock_path: &PathBuf, ns_needle: &str) -> Vec<Rect> {
    let Ok(json) = query_ipc(sock_path, "j/layers") else {
        return Vec::new();
    };

    let mut rects = Vec::new();
    let mut search_from = 0;

    while let Some(ns_pos) = json[search_from..].find("\"namespace\"") {
        let abs_ns_pos = search_from + ns_pos;
        let after_key = &json[abs_ns_pos + "\"namespace\"".len()..];

        let ns_matches = after_key
            .split_once(':')
            .and_then(|(_, rest)| rest.trim_start().strip_prefix('"'))
            .and_then(|rest| rest.split('"').next())
            .map(|ns| ns.contains(ns_needle))
            .unwrap_or(false);

        if ns_matches {
            let obj_start = json[..abs_ns_pos].rfind('{').unwrap_or(0);
            let obj_slice = &json[obj_start..abs_ns_pos.min(json.len()).max(obj_start)];
            if let (Some(x), Some(y), Some(w), Some(h)) = (
                extract_int_field(obj_slice, "\"x\""),
                extract_int_field(obj_slice, "\"y\""),
                extract_int_field(obj_slice, "\"w\""),
                extract_int_field(obj_slice, "\"h\""),
            ) && w > 0
                && h > 0
            {
                rects.push(Rect { x, y, w, h });
            }
        }

        search_from = abs_ns_pos + "\"namespace\"".len();
    }

    rects
}

fn extract_int_field(slice: &str, key: &str) -> Option<i32> {
    let pos = slice.rfind(key)?;
    let after_colon = slice[pos + key.len()..].split_once(':')?.1.trim_start();
    let mut digits = String::new();

    for (idx, ch) in after_colon.char_indices() {
        if (idx == 0 && ch == '-') || ch.is_ascii_digit() {
            digits.push(ch);
        } else {
            break;
        }
    }
    digits.parse::<i32>().ok()
}

fn set_ashell_vis(visible: bool) {
    let _ = Command::new("ashell")
        .args(["msg", "set-visibility", &format!("{visible}")])
        .status();

    unsafe {
        VISIBLE = visible;
    }
}

fn main() -> Result<(), String> {
    let cmd_sock = command_socket_path()?;

    set_ashell_vis(false); // Start hidden

    let mut timer: u64 = 0;
    loop {
        if let Ok((x, y)) = query_cursor(&cmd_sock) {
            unsafe {
                if VISIBLE {
                    // Visible: stay shown while hovering bar; hide only after leaving
                    let rects = query_bar_rects(&cmd_sock, ASHELL_NAMESPACE);
                    let is_hovering_bar = rects.iter().any(|r| r.contains(x, y));

                    if !is_hovering_bar {
                        if timer >= HIDE_TIMEOUT_MS {
                            set_ashell_vis(false);
                            timer = 0;
                        } else {
                            timer += POLL_MS;
                        }
                    } else {
                        timer = 0;
                    }
                } else {
                    if y <= SHOW_HEIGHT {
                        set_ashell_vis(true);
                        timer = 0;
                    }
                }
            }
        }
        thread::sleep(Duration::from_millis(POLL_MS));
    }
}
