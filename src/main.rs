use std::os::unix::net::UnixStream;
use std::io::Read;
use std::{io::BufRead, path::PathBuf, thread};

fn main() {
    let Ok(xdg_runtime_dir) = std::env::var("XDG_RUNTIME_DIR") else {
        panic!("XDG_RUNTIME_DIR env var is not set");
    };

    let Ok(hyprland_sig) = std::env::var("HYPRLAND_INSTANCE_SIGNATURE") else {
        panic!("HYPRLAND_INSTANCE_SIGNATURE env var is not set");
    };

    let socket_path = PathBuf::from(xdg_runtime_dir).join("hypr").join(hyprland_sig).join(".socket2.sock");
    println!("socket path = {socket_path:?}");

    let Ok(mut stream) = UnixStream::connect(socket_path) else {
        panic!("UnixStream could not connect to socket");
    };

    loop {
        let mut buf = [0; 4096];

        let num_read = stream.read(&mut buf).unwrap();
        if num_read == 0 {
            break;
        }
        let buf = &buf[..num_read];
        let Ok(string) = String::from_utf8(buf.to_vec()) else {
            println!("Got invalid UTF-8");
            continue;
        };

        let lines: Vec<&str> = string.split("\n").filter(|l| !l.is_empty()).collect();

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
    let proc = std::process::Command::new("notify-send")
        .arg("-r")
        .arg("502")
        .arg("-a")
        .arg("Hyprlander")
        .arg("-t")
        .arg("4000")
        .arg("Workspace")
        .arg(params)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn();
    let Ok(mut proc) = proc else {
        println!("Failed to spawn notify-send");
        return;
    };
    let stdout = proc.stdout.as_mut().unwrap();
    let stdout_reader = std::io::BufReader::new(stdout);

    for line in stdout_reader.lines() {
        println!("notify-send: {line:?}");
    }
}