#!/bin/bash
# test-deb.sh LEAFDESK.deb IMAGE SHOTS
# Installs the package in a clean container of IMAGE (such as debian:12), opens an EPUB and
# a PDF there, removes it, and checks that the reader's files are untouched. The container
# gets nothing but the package, so a missing dependency shows. The virtual screen and the
# tools that look at it run outside. Needs docker, xvfb, openbox, x11-utils and imagemagick.
set -euo pipefail
deb=$(realpath "$1") image=$2 shots=$3
cd "$(dirname "$0")/.."
mkdir -p "$shots"
display=:97
box=
clean() {
  [[ -z $box ]] || docker rm -f "$box" >/dev/null
  jobs -p | xargs -r kill 2>/dev/null || true
}
trap clean EXIT
fail() { echo "FAIL $image: $*" >&2; exit 1; }
pass() { echo "PASS $image: $*"; }

Xvfb $display -ac -noreset -screen 0 1280x900x24 >/dev/null 2>&1 &
sleep 2
DISPLAY=$display openbox >/dev/null 2>&1 &

begin() {
  box=$(docker run -d --ipc=host -v /tmp/.X11-unix:/tmp/.X11-unix -e DISPLAY=$display \
    -e LEAFDESK_SMOKE_PROBE=1 -e LIBGL_ALWAYS_SOFTWARE=1 -e WEBKIT_DISABLE_DMABUF_RENDERER=1 \
    -e DEBIAN_FRONTEND=noninteractive "$image" sleep infinity)
  docker cp -q "$deb" "$box:/tmp/leafdesk.deb"
  root apt-get update -qq
}
root() { docker exec "$box" "$@"; }
reader() { docker exec -u reader -w /home/reader -e HOME=/home/reader "$box" "$@"; }
packages() { root dpkg-query -W -f '${Package} ${Status}\n' | sort; }
home() { root bash -c 'cd /home/reader && find . -type f -print0 | sort -z | xargs -0 sha256sum'; }

# The command a person would type.
begin
root apt-get install -y -qq /tmp/leafdesk.deb >"$shots/install.txt" 2>&1 || { tail -30 "$shots/install.txt"; fail "apt does not install it"; }
root leafdesk --version || fail "does not run"
pass "apt install /tmp/leafdesk.deb"
docker rm -f "$box" >/dev/null

# Again with only what the package says it cannot do without.
begin
before=$(packages)
root apt-get install -y -qq --no-install-recommends /tmp/leafdesk.deb >"$shots/install-least.txt" 2>&1 || fail "does not install without recommended packages"
if root ldd /usr/bin/leafdesk | grep "not found$"; then fail "libraries are missing"; fi
files=$(root dpkg -L leafdesk)
root useradd -m reader
for book in garden.epub plate.pdf; do
  docker cp -q "tests/fixtures/$book" "$box:/home/reader/$book"
  root chown reader "/home/reader/$book"
done
reader leafdesk capture garden.epub >/dev/null || fail "cannot keep a book in the library"

# show NAME [ENV=...] FILE: opens FILE, takes a picture, and leaves the app closed.
show() {
  local name=$1; shift
  local set=()
  while [[ $1 == *=* ]]; do set+=(-e "$1"); shift; done
  docker exec -d -u reader -w /home/reader -e HOME=/home/reader "${set[@]}" "$box" \
    /bin/sh -c 'exec /usr/bin/leafdesk "$1" >"/tmp/$2.txt" 2>&1' sh "$1" "$name"
  for _ in {1..40}; do
    window=$(DISPLAY=$display xwininfo -root -tree | awk '$2 == "\"Leafdesk\":" {print $1; exit}')
    if [[ -n $window ]]; then
      [[ $1 != *.epub ]] || root grep -q '^LEAFDESK_PAINTED ' "/tmp/$name.txt" && break
    fi
    sleep 1
  done
  sleep 6
  docker cp -q "$box:/tmp/$name.txt" "$shots/$name.txt"
  [[ -n $window ]] || { cat "$shots/$name.txt"; fail "no window for $1"; }
  class=$(DISPLAY=$display xprop -id "$window" WM_CLASS)
  DISPLAY=$display import -window root "$shots/$name.png"
  DISPLAY=$display xkill -id "$window" >/dev/null
  sleep 2
}
magenta() { # how many pixels have the colour of the box in plate.pdf
  convert "$1" -fuzz 6% -fill black +opaque '#cc1a99' -fill white -opaque '#cc1a99' -format '%[fx:int(mean*w*h+0.5)]' info:
}

show epub garden.epub
grep -F '"title":"First light"' "$shots/epub.txt" | grep -qF 'At dawn the garden held its breath.' || { cat "$shots/epub.txt"; fail "the EPUB was not drawn"; }
pass "the app starts and the EPUB opens"
[[ $class == *'"leafdesk"'* ]] || fail "the window does not match its menu entry: $class"
root grep -qx 'Exec=leafdesk %f' /usr/share/applications/leafdesk.desktop
root test -s /usr/share/icons/hicolor/256x256/apps/leafdesk.png
pass "menu entry, icon and window belong together"

show pdf plate.pdf
seen=$(magenta "$shots/pdf.png")
(( seen > 5000 )) || fail "the PDF page is not shown ($seen pixels of its box)"
# The same without Poppler shows only text, so the check above can fail.
show pdf-no-poppler PATH=/nowhere plate.pdf
without=$(magenta "$shots/pdf-no-poppler.png")
(( without < 100 )) || fail "the PDF check does not tell a page from its text ($without pixels)"
pass "the PDF page shows ($seen pixels of its box; $without without Poppler)"

kept=$(home)
grep -q '\.md$' <<< "$kept" || { echo "$kept"; fail "no library to protect"; }
root apt-get purge -y -qq leafdesk >/dev/null 2>&1 || fail "does not uninstall"
left=$(while read -r file; do [[ $file == *leafdesk* ]] && root test -e "$file" && echo "$file"; done <<< "$files" || true)
[[ -z $left ]] || fail "left behind: $left"
[[ $(home) == "$kept" ]] || fail "removing it changed the reader's files"
# Nothing the package asks for by name may stay. Other packages can: a bare container has no
# systemd or adduser, and apt does not take those out again once something brings them in.
root apt-get autoremove -y -qq --purge -o APT::AutoRemove::RecommendsImportant=false \
  -o APT::AutoRemove::SuggestsImportant=false >/dev/null 2>&1
new=$(comm -13 <(echo "$before" | cut -d' ' -f1 | sort) <(packages | cut -d' ' -f1 | sort))
asked=$(dpkg-deb -f "$deb" Depends | tr ',|' '\n\n' | awk 'NF {print $1}' | sort -u)
kept_back=$(comm -12 <(echo "$new") <(printf 'leafdesk\n%s\n' "$asked" | sort -u))
[[ -z $kept_back ]] || fail "still installed after autoremove: $kept_back"
[[ -z $new ]] || echo "Base packages the bare image did not have, kept by apt: $(tr '\n' ' ' <<< "$new")"
pass "removed cleanly; $(wc -l <<< "$kept") files of the reader's are unchanged"
