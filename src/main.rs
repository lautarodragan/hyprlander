mod command;
mod get_socket;

use crate::command::{exec, exec_batch, get_active_workspace, Layout};
use crate::get_socket::get_socket;
use std::io::Read;

fn main() {
    listen();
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
            // println!("{event}: {params}");

            if event == "workspace" {
                notify(params);
                let ws = get_active_workspace();
                // println!("{:#?}", ws);

                match ws.tiled_layout {
                    Layout::Dwindle => {
                        println!("layout = dwindle");
                        let r = exec_batch([
                            "keyword unbind $mod1, Tab",
                            "keyword bind $mod1,Tab,cyclenext",
                        ]);
                        println!("{:?}", r);
                    }
                    Layout::Master => {
                        println!("layout = master");
                    }
                    Layout::Scrolling => {
                        println!("layout = scrolling");
                        let r = exec_batch([
                            "keyword unbind $mod1, Tab",
                            "keyword bind $mod1,Tab,layoutmsg, focus r",
                        ]);
                        println!("{:?}", r);
                    }
                    Layout::Monocle => {
                        println!("layout = monocle");
                    }
                }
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
