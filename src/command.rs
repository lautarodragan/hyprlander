use crate::get_socket::get_socket;
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::io::Write;

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    Dwindle,
    Master,
    Scrolling,
    Monocle,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ActiveWorkspace {
    pub id: usize,
    pub name: String,
    pub monitor: String,
    #[serde(rename = "monitorID")]
    pub monitor_id: usize,
    pub windows: usize,
    #[serde(rename = "hasfullscreen")]
    pub has_fullscreen: bool,
    #[serde(rename = "lastwindow")]
    pub last_window: String,
    #[serde(rename = "lastwindowtitle")]
    pub last_window_title: String,
    pub ispersistent: bool,
    #[serde(rename = "tiledLayout")]
    pub tiled_layout: Layout,
}

pub fn exec(request: &str) -> String {
    exec_batch([request])
}

pub fn exec_batch<'a>(requests: impl AsRef<[&'a str]>) -> String {
    let requests = requests.as_ref();
    let mut stream = get_socket(true);
    if requests.len() > 1 {
        stream.write_all("[[BATCH]]".as_bytes()).unwrap();
    }
    for part in requests {
        stream.write_all(part.as_bytes()).unwrap();
    }
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

pub fn get_active_workspace() -> ActiveWorkspace {
    let r = exec("j/activeworkspace");
    serde_json::from_str(r.as_str()).unwrap()
}
