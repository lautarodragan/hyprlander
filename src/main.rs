use std::os::unix::net::UnixStream;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::io::Write;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct ActiveWorkspace {
    id: usize,
    name: String,
    monitor: String,
    monitorID: usize,
    windows: usize,
    hasfullscreen: bool,
    lastwindow: String,
    lastwindowtitle: String,
    ispersistent: bool,
    tiledLayout: String,
}

fn get_socket(write: bool) -> UnixStream {
    let Ok(xdg_runtime_dir) = std::env::var("XDG_RUNTIME_DIR") else {
        panic!("XDG_RUNTIME_DIR env var is not set");
    };

    let Ok(hyprland_sig) = std::env::var("HYPRLAND_INSTANCE_SIGNATURE") else {
        panic!("HYPRLAND_INSTANCE_SIGNATURE env var is not set");
    };

    let socket_name = if write {
        ".socket.sock"
    } else {
        ".socket2.sock"
    };

    let socket_path = PathBuf::from(xdg_runtime_dir)
        .join("hypr")
        .join(hyprland_sig)
        .join(socket_name);

    let Ok(stream) = UnixStream::connect(socket_path.as_path()) else {
        panic!("UnixStream could not connect to socket {socket_path:?}");
    };

    stream
}

fn main() {
    // listen();
    let r = hyprctl("j/activeworkspace");
    let json: ActiveWorkspace = serde_json::from_str(r.as_str()).unwrap();
    println!("json = {:#?}", json);
}

fn listen() {
    let mut stream = get_socket(false);

    loop {
        let mut buf = [0; 4096];

        let num_read = stream.read(&mut buf).unwrap();
        if num_read == 0 {
            println!("Zero bytes read?");
            continue;
        }
        let buf = &buf[..num_read];
        let Ok(string) = String::from_utf8(buf.to_vec()) else {
            println!("Got invalid UTF-8");
            continue;
        };

        let lines: Vec<&str> = string.lines().filter(|l| !l.is_empty()).collect();

        for line in lines {
            let parts: Vec<&str> = line.split(">>").collect();
            let [event, params]: [&str] = parts[..] else {
                println!("unexpected hyprland message format: {line}");
                continue;
            };
            println!("{event}: {params}");

            if event == "workspace" {
                notify(params);
            }
        }
    }
}

fn notify(params: &str) {
    let result = notify_rust::Notification::new()
        .appname("Hyprlander")
        .summary("Workspace")
        .body(params)
        .id(502)
        .timeout(4000)
        .show();

    if let Err(e) = result {
        println!("Failed to send notification: {e}");
    }
}

fn hyprctl(request: &str) -> String {
    let mut stream = get_socket(true);
    stream.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}