#!/bin/sh
# Before the files go, but not for an update.
set -e
if [ -d /run/systemd/system ]; then
  systemctl disable --now otcenter.service || true
fi
echo "Veriler ve yedekler duruyor / Data and backups stay: /var/lib/otcenter"
