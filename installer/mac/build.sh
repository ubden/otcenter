#!/bin/bash
# Makes the package for a Mac from programs that are built already. They are for both kinds of
# processor, joined with lipo.
#
#   installer/mac/build.sh <folder with the programs> <folder for the packages>
#
# The package is not signed by a developer known to Apple, so macOS asks before it opens it.
# Nothing is uploaded.
set -euo pipefail
from=$(cd "$1" && pwd) root=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "$2"
out=$(cd "$2" && pwd)
version=$(cd "$root" && cargo metadata --no-deps --offline --format-version 1 |
  node -e 'const a=JSON.parse(require("fs").readFileSync(0,"utf8"));console.log(a.packages.find(p=>p.name==="otc-server").version)')
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "The version has to be three numbers: $version" >&2; exit 1; }
for program in otcenter otcenter-bridge; do
  lipo "$from/$program" -verify_arch x86_64 arm64
  for processor in arm64 x86_64; do
    says=$(arch "-$processor" "$from/$program" --version)
    [[ $says == *" $version" ]] || { echo "$program is of another version: $says" >&2; exit 1; }
  done
  if otool -L "$from/$program" | grep '^[[:space:]]' | grep -vE '^[[:space:]]+(/usr/lib/|/System/Library/)'; then
    echo "$program needs a library that macOS does not have" >&2
    exit 1
  fi
done

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tree=$work/tree
put() { mkdir -p "$(dirname "$tree/$3")" && install -m "$1" "$2" "$tree/$3"; }
# Where Homebrew was installed on an Intel Mac, /usr/local/bin belongs to an ordinary user. Whoever
# could replace the program there would get the rights of the service, and with them the stored
# passwords. So only links lie there.
mkdir -p "$tree/usr/local/bin"
for program in otcenter otcenter-bridge; do
  put 755 "$from/$program" "usr/local/libexec/otcenter/$program"
  ln -s "../libexec/otcenter/$program" "$tree/usr/local/bin/$program"
done
put 755 "$root/installer/mac/addresses.sh" usr/local/libexec/otcenter/addresses.sh
put 755 "$root/installer/mac/uninstall.sh" usr/local/libexec/otcenter/uninstall.sh
put 644 "$root/installer/mac/com.ubden.otcenter.plist" Library/LaunchDaemons/com.ubden.otcenter.plist
put 644 "$root/installer/mac/com.ubden.otcenter.addresses.plist" Library/LaunchDaemons/com.ubden.otcenter.addresses.plist
doc=usr/local/share/doc/otcenter
put 644 "$root/LICENSE" "$doc/LICENSE.txt"
put 644 "$root/docs/kurulum-linux-mac.md" "$doc/kurulum-linux-mac.md"
put 644 "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" "$doc/RUST-LIBRARY-LICENSES.html"
(cd "$root" && CARGO_BUILD_TARGET=aarch64-apple-darwin,x86_64-apple-darwin \
  node installer/licences.mjs "$tree/$doc/THIRD-PARTY-LICENSES.txt")
plutil -lint "$tree"/Library/LaunchDaemons/*.plist

scripts=$work/scripts
cp -R "$root/installer/mac/scripts" "$scripts"
chmod 755 "$scripts"/*
pkgbuild --root "$tree" --scripts "$scripts" --identifier com.ubden.otcenter --version "$version" \
  --install-location / --ownership recommended "$work/plain.pkg"
# Folders such as /usr/local/bin that are there already keep their owner; Homebrew needs that.
pkgutil --expand "$work/plain.pkg" "$work/flat"
sed -i '' 's/overwrite-permissions="true"/overwrite-permissions="false"/' "$work/flat/PackageInfo"
grep -q 'overwrite-permissions="false"' "$work/flat/PackageInfo"
pkgutil --flatten "$work/flat" "$out/OTCenter-$version-macos.pkg"

# Without installation
name=OTCenter-$version-macos
mkdir "$work/$name"
install -m 755 "$from/otcenter" "$from/otcenter-bridge" "$root/installer/linux/start.sh" "$work/$name/"
install -m 755 "$root/installer/mac/addresses.sh" "$work/$name/"
cp "$tree/$doc/"* "$work/$name/"
COPYFILE_DISABLE=1 tar -C "$work" -czf "$out/$name.tar.gz" "$name"
ls -l "$out"
