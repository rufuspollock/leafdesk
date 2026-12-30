#!/bin/bash
# package-deb.sh BINARY VERSION OUT.deb
# Makes the Debian and Ubuntu package from an x86_64 Linux build. Needs dpkg-dev, binutils
# and librsvg2-bin. What it installs is checked on clean systems by scripts/test-deb.sh.
set -euo pipefail
[[ $# == 3 ]] || { echo "usage: $0 BINARY VERSION OUT.deb" >&2; exit 2; }
binary=$(realpath "$1") version=$2 out=$(realpath -m "$3")
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
root=$work/root
doc=$root/usr/share/doc/leafdesk

install -Dm 755 "$binary" "$root/usr/bin/leafdesk"
strip --strip-unneeded "$root/usr/bin/leafdesk"
install -Dm 644 scripts/leafdesk.desktop "$root/usr/share/applications/leafdesk.desktop"
icons=$root/usr/share/icons/hicolor
install -Dm 644 assets/leafdesk.svg "$icons/scalable/apps/leafdesk.svg"
for size in 48 64 128 256; do
  mkdir -p "$icons/${size}x$size/apps"
  rsvg-convert -w $size -h $size assets/leafdesk.svg -o "$icons/${size}x$size/apps/leafdesk.png"
done
mkdir -p "$doc"
install -m 644 assets/fonts/NOTICE.md assets/fonts/OFL-literata.txt assets/fonts/OFL-source-sans.txt \
  assets/fonts/OFL-ia-writer.txt assets/fonts/LICENSE-et-book.txt "$doc/"
install -m 644 assets/fonts/OFL.txt "$doc/IBM-Plex-License.txt"
cat > "$doc/copyright" <<EOF
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: Leafdesk
Source: https://github.com/rufuspollock/leafdesk

Files: *
Copyright: Rufus Pollock
License: Apache-2.0
 On Debian systems the full text is in /usr/share/common-licenses/Apache-2.0.
 The bundled typefaces have their own licences: see NOTICE.md and the files beside it.
EOF
chmod 644 "$doc/copyright"

# The libraries the binary links to, with the lowest versions that have what it uses.
mkdir -p "$work/debian"
printf 'Source: leafdesk\n\nPackage: leafdesk\nArchitecture: amd64\n' > "$work/debian/control"
linked=$(cd "$work" && dpkg-shlibdeps -O "$root/usr/bin/leafdesk" | sed -n 's/^shlibs:Depends=//p')
[[ -n $linked ]] || { echo "No libraries found for $binary" >&2; exit 1; }
# Rust's standard library uses a few newer glibc functions only when they are there. They
# are weak, and dpkg-shlibdeps would ask for a glibc that Ubuntu 22.04 does not have.
glibc=$(objdump -T "$root/usr/bin/leafdesk" | awk '/\*UND\*/ && $2 != "w"' | grep -oE 'GLIBC_[0-9.]+' | sed 's/GLIBC_//' | sort -Vu | tail -1)
# Ubuntu 24.04 and Debian 13 renamed some packages with a t64 ending; older systems have
# the plain names.
linked=$(sed -E -e "s/libc6 \(>= [^)]*\)/libc6 (>= $glibc)/" -e 's/([a-z0-9.+-]+)t64( \([^)]*\))?/\1t64\2 | \1\2/g' <<< "$linked")
# Loaded or run rather than linked: Vulkan and a driver for it to draw, Poppler for PDF pages.
depends="$linked, libvulkan1, mesa-vulkan-drivers | vulkan-icd, poppler-utils"

mkdir -p "$root/DEBIAN" "$(dirname "$out")"
cat > "$root/DEBIAN/control" <<EOF
Package: leafdesk
Version: $version
Architecture: amd64
Maintainer: Rufus Pollock <rufuspollock@users.noreply.github.com>
Installed-Size: $(du -k -s "$root/usr" | cut -f1)
Depends: $depends
Recommends: xdg-desktop-portal, xdg-desktop-portal-gtk | xdg-desktop-portal-backend, libglib2.0-bin
Suggests: git, rclone
Section: text
Priority: optional
Homepage: https://leafdesk.app
Description: desktop reader for books and papers
 Leafdesk reads EPUB, PDF and Markdown, and keeps highlights and margin notes as
 plain Markdown files beside the books. Its library and notes stay on this computer,
 and removing the package leaves them alone.
EOF
(cd "$root" && find usr -type f -print0 | sort -z | xargs -0 md5sum) > "$root/DEBIAN/md5sums"
find "$root" -type d -exec chmod 755 {} +
chmod 644 "$root/DEBIAN/control" "$root/DEBIAN/md5sums"
dpkg-deb --root-owner-group -Zxz --build "$root" "$out" >/dev/null
echo "$out"
