#!/bin/bash
# Makes the packages for Linux from programs that are built already.
#
#   installer/linux/build.sh <folder with the programs> <x86_64|aarch64> <folder for the packages>
#
# Needs dpkg-deb, rpmbuild, node and pnpm. The programs are built for musl, so that they run on
# every distribution. Nothing is uploaded.
set -euo pipefail
from=$(realpath "$1") arch=$2 root=$(realpath "$(dirname "$0")/../..")
mkdir -p "$3"
out=$(realpath "$3")
version=$(cd "$root" && cargo metadata --no-deps --offline --format-version 1 |
  node -e 'const a=JSON.parse(require("fs").readFileSync(0,"utf8"));console.log(a.packages.find(p=>p.name==="otc-server").version)')
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "The version has to be three numbers: $version" >&2; exit 1; }
case $arch in
  x86_64) deb=amd64 ;;
  aarch64) deb=arm64 ;;
  *) echo "Unknown kind of computer: $arch" >&2; exit 1 ;;
esac
for program in otcenter otcenter-bridge; do
  # On the kind of computer that the package is for.
  says=$("$from/$program" --version)
  [[ $says == *" $version" ]] || { echo "$program is of another version: $says" >&2; exit 1; }
done

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

papers() {
  install -Dm644 "$root/LICENSE" "$1/LICENSE.txt"
  install -Dm644 "$root/docs/kurulum-linux-mac.md" "$1/kurulum-linux-mac.md"
  install -Dm644 "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" "$1/RUST-LIBRARY-LICENSES.html"
  (cd "$root" && CARGO_BUILD_TARGET=$arch-unknown-linux-musl node installer/licences.mjs "$1/THIRD-PARTY-LICENSES.txt")
  chmod 644 "$1/THIRD-PARTY-LICENSES.txt"
}

# What an installation has, for both kinds of package.
tree=$work/tree
install -Dm755 "$from/otcenter" "$tree/usr/bin/otcenter"
install -Dm755 "$from/otcenter-bridge" "$tree/usr/bin/otcenter-bridge"
install -Dm644 "$root/installer/linux/otcenter.service" "$tree/usr/lib/systemd/system/otcenter.service"
papers "$tree/usr/share/doc/otcenter"

about='Central management of PLCs, panels and industrial computers'
home='https://github.com/ubden/otcenter'

# Debian, Ubuntu, Raspberry Pi OS
debian=$work/debian
cp -a "$tree" "$debian"
mkdir "$debian/DEBIAN"
install -m755 "$root/installer/linux/after-install.sh" "$debian/DEBIAN/postinst"
{
  echo '#!/bin/sh'
  echo '[ "$1" = remove ] || exit 0'
  tail -n +2 "$root/installer/linux/before-remove.sh"
} > "$debian/DEBIAN/prerm"
chmod 755 "$debian/DEBIAN/prerm"
cat > "$debian/DEBIAN/control" <<END
Package: otcenter
Version: $version
Architecture: $deb
Maintainer: Ubden <support@ubden.com>
Installed-Size: $(du -sk "$tree" | cut -f1)
Depends: passwd, iputils-ping | inetutils-ping, ca-certificates
Section: net
Priority: optional
Homepage: $home
Description: $about
 Watches the devices of a plant, keeps the versions of their programs and
 shows everything in the browser of this computer.
END
# Debian 11 cannot open the packing that Ubuntu uses by itself.
dpkg-deb -Zxz --root-owner-group --build "$debian" "$out/otcenter_${version}_$deb.deb"

# Fedora, Red Hat, AlmaLinux, openSUSE
cat > "$work/otcenter.spec" <<END
Name: otcenter
Version: $version
Release: 1
Summary: $about
License: AGPL-3.0-or-later
URL: $home
Vendor: Ubden
Requires: /usr/sbin/useradd, /usr/bin/ping, ca-certificates
AutoReqProv: no
%global debug_package %{nil}
%global _build_id_links none
%global __strip /bin/true
%description
Watches the devices of a plant, keeps the versions of their programs and
shows everything in the browser of this computer.
%install
mkdir -p %{buildroot}
cp -a $tree/. %{buildroot}/
%post -f $root/installer/linux/after-install.sh
%preun
[ "\$1" = 0 ] || exit 0
$(tail -n +2 "$root/installer/linux/before-remove.sh")
%files
%attr(755,root,root) /usr/bin/otcenter
%attr(755,root,root) /usr/bin/otcenter-bridge
%attr(644,root,root) /usr/lib/systemd/system/otcenter.service
%attr(-,root,root) /usr/share/doc/otcenter
END
rpmbuild -bb --quiet --target "$arch" --define "_topdir $work/rpm" "$work/otcenter.spec"
cp "$work/rpm/RPMS/$arch/otcenter-$version-1.$arch.rpm" "$out/"

# Without installation
name=OTCenter-$version-linux-$arch
mkdir "$work/$name"
install -m755 "$from/otcenter" "$from/otcenter-bridge" "$work/$name/"
cp "$tree/usr/share/doc/otcenter/"* "$work/$name/"
install -m755 "$root/installer/linux/start.sh" "$work/$name/"
tar -C "$work" --owner=0 --group=0 --numeric-owner -czf "$out/$name.tar.gz" "$name"
ls -l "$out"
