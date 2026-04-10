install:
  cargo install --path .
enable:
  systemctl --user enable --now ./hyprlander.service
disable:
  systemctl --user disable --now hyprlander.service
restart:
  systemctl --user restart --now hyprlander.service
stop:
  systemctl --user stop --now hyprlander.service
status:
  systemctl --user status hyprlander.service
logs:
  journalctl --user -fu hyprlander.service
