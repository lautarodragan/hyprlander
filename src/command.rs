use crate::get_socket::get_socket;
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::io::Write;

#[derive(Serialize, Deserialize, Debug)]
pub struct ActiveWorkspace {
    id: usize,
    name: String,
    monitor: String,
    #[serde(rename = "monitorID")]
    monitor_id: usize,
    windows: usize,
    #[serde(rename = "hasfullscreen")]
    has_fullscreen: bool,
    #[serde(rename = "lastwindow")]
    last_window: String,
    #[serde(rename = "lastwindowtitle")]
    last_window_title: String,
    ispersistent: bool,
    #[serde(rename = "tiledLayout")]
    tiled_layout: String,
}

pub fn exec(request: &str) -> String {
    let mut stream = get_socket(true);
    stream.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

pub fn get_active_workspace() -> ActiveWorkspace {
    let r = exec("j/activeworkspace");
    serde_json::from_str(r.as_str()).unwrap()
}
