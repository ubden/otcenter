#!/bin/sh
# After the files are in place, for .deb and .rpm alike. Also runs after an update.
set -e

if ! getent passwd otcenter >/dev/null; then
  useradd --system --user-group --home-dir /var/lib/otcenter --no-create-home \
    --shell /usr/sbin/nologin otcenter
fi

# Not there in a container.
if [ -d /run/systemd/system ]; then
  systemctl daemon-reload
  # The first installation is "configure" without an older version (.deb) or 1 (.rpm). An update
  # does not switch on what somebody has switched off.
  case "$1:$2" in
    configure: | 1:)
      systemctl enable otcenter.service
      systemctl restart otcenter.service
      echo "OTCenter: http://127.0.0.1:8470"
      ;;
    *) systemctl try-restart otcenter.service || true ;;
  esac
fi
