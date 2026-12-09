# README cover

`cover.svg` (desktop) and `cover-phone.svg` (phone) are drawn by hand: a Mac with two Claude Desktop windows on different accounts, a terminal on `claude-work`, and a Dock with one icon per account.

The app icons inside them are what `cma` produces: Claude's icon as macOS renders it, read from the Claude.app installed on the author's Mac and recoloured with cma's own tint (orange is the untouched default account, then graphite, steel and mist). They are embedded as PNG so the SVG is self-contained. The Claude icon belongs to Anthropic; this project is not affiliated with Anthropic.

Export after editing an SVG (needs rsvg-convert and cwebp):

```bash
rsvg-convert -w 1800 -o /tmp/c.png docs/art/cover/cover.svg && cwebp -q 88 -m 6 -sharp_yuv /tmp/c.png -o docs/art/cover/cover.webp
rsvg-convert -w 900 -o /tmp/p.png docs/art/cover/cover-phone.svg && cwebp -q 88 -m 6 -sharp_yuv /tmp/p.png -o docs/art/cover/cover-phone.webp
```
