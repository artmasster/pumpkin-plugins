#!/usr/bin/env bash
# Build the share card, tab icon and iOS icon with the site's artwork.
# Requires ImageMagick, fontconfig, fonttools with Brotli and gdk-pixbuf-thumbnailer with librsvg.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SITE="$ROOT/site"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
mkdir "$WORK/fonts"
for font in "$SITE"/fonts/*-700-latin*.woff2; do
  fonttools ttLib.woff2 decompress -q -o "$WORK/fonts/$(basename "$font" .woff2).ttf" "$font"
done
export FONTCONFIG_FILE="$WORK/fonts.conf"
printf '<fontconfig><dir>%s</dir><cachedir>%s</cachedir></fontconfig>\n' \
  "$WORK/fonts" "$WORK/cache" > "$FONTCONFIG_FILE"
for family in "Playpen Sans Thai" Sarabun; do
  if [[ "$(fc-match -f '%{family}' "$family:style=Bold:lang=en")" != "$family" ]]; then
    echo "Missing $family in $SITE/fonts" >&2
    exit 1
  fi
done

# Embed trusted local art. The SVG loader cannot access external files.
svg="$(sed -n '/^<svg /,/^<\/svg>/p' "$ROOT/scripts/og-image.html")"
for art in island pumpkin-plugins; do
  convert "$SITE/img/$art.webp" -strip "$WORK/$art.png"
  ref="../site/img/$art.webp"
  [[ "$svg" == *"$ref"* ]] || { echo "Missing $ref in share template" >&2; exit 1; }
  svg="${svg/"$ref"/data:image\/png;base64,$(base64 -w0 "$WORK/$art.png")}"
done
printf '%s\n' "$svg" > "$WORK/card.svg"
gdk-pixbuf-thumbnailer -s 2400 "$WORK/card.svg" "$WORK/card.png"
convert "$WORK/card.png" -resize 1200x630 -strip -sampling-factor 4:4:4 -quality 89 -interlace JPEG "$WORK/og.jpg"

# The favicon is transparent. Touch icons need an opaque background and safe margins.
gdk-pixbuf-thumbnailer -s 256 "$SITE/favicon.svg" "$WORK/tab.png"
convert "$WORK/tab.png" -resize 32x32 -strip "$WORK/favicon-32.png"
convert "$WORK/pumpkin-plugins.png" -resize 154x154 -gravity center -background '#0a101e' \
  -extent 180x180 -alpha remove -alpha off -strip "$WORK/apple-touch-icon.png"
# Check every output before replacing a published file.
check_image() {
  local actual
  actual="$(identify -format '%m %wx%h' "$WORK/$1")"
  [[ "$actual" == "$2" ]] || { echo "$1 expected $2, got $actual" >&2; exit 1; }
}
check_image og.jpg 'JPEG 1200x630'
check_image favicon-32.png 'PNG 32x32'
check_image apple-touch-icon.png 'PNG 180x180'
install -m 644 "$WORK"/{og.jpg,favicon-32.png,apple-touch-icon.png} "$SITE/"
identify "$SITE"/{og.jpg,favicon-32.png,apple-touch-icon.png}
