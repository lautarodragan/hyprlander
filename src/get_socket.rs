use std::os::unix::net::UnixStream;
use std::path::PathBuf;

pub fn get_socket(write: bool) -> UnixStream {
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
