use std::io::Write;
use std::io::Read;
use serde::{Deserialize, Serialize};
use crate::get_socket::get_socket;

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

pub fn hyprctl(request: &str) -> String {
    let mut stream = get_socket(true);
    stream.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

pub fn get_active_workspace() -> ActiveWorkspace {
    let r = hyprctl("j/activeworkspace");
    serde_json::from_str(r.as_str()).unwrap()
}