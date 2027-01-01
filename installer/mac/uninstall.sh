#!/bin/sh
# Removes OTCenter from this Mac:  sudo /usr/local/libexec/otcenter/uninstall.sh
# The data and the backups stay.
[ "$(id -u)" = 0 ] || { echo "sudo $0" >&2; exit 1; }
for name in com.ubden.otcenter com.ubden.otcenter.addresses; do
  launchctl bootout "system/$name" 2>/dev/null
  rm -f "/Library/LaunchDaemons/$name.plist"
done
rm -f /usr/local/bin/otcenter /usr/local/bin/otcenter-bridge
rm -rf /usr/local/share/doc/otcenter /usr/local/libexec/otcenter
pkgutil --forget com.ubden.otcenter >/dev/null
echo "Veriler ve yedekler duruyor / Data and backups stay: /Library/Application Support/OTCenter"
