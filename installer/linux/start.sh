#!/bin/sh
# OTCenter kurulmadan çalışır. Veriler bu klasörde, "data" altında durur. Durdurmak için Ctrl+C.
# OTCenter without installation. The data stays in this folder, below "data". Ctrl+C stops it.
cd "$(dirname "$0")" || exit 1
address=http://127.0.0.1:8470
(
  sleep 3
  if command -v open >/dev/null; then open "$address"; elif command -v xdg-open >/dev/null; then xdg-open "$address"; fi
) >/dev/null 2>&1 &
echo "$address"
# The data is for this account only.
umask 077
# Every device and page needs a connection of its own, and a Mac allows only 256 at first.
n=$(ulimit -n)
[ "$n" = unlimited ] || [ "$n" -ge 8192 ] || ulimit -n 8192 2>/dev/null || true
exec ./otcenter --data "$PWD/data" run
