---
name: pi-dispaly-qr-code
description: Display a scannable QR code directly in a dark terminal or chat response
argument-hint: "<url-or-text>"
allowed-tools:
  - exec
---

# Display a QR code on screen

Use this skill when the user asks to display, show, or scan a QR code on the
Raspberry Pi terminal or in the Devin conversation.

## Required behavior

Do **not** only create a PNG, link to a PNG, or reference an image file. The
user may see only the file reference rather than the image. Do **not** paste raw
`qrencode -t ANSIUTF8` output either; its terminal escape sequences may not
render correctly in the conversation.

Instead:

1. Generate compact Unicode half-block QR output with the repository helper:
   ```sh
   scripts/pi-dispaly-qr-code '<url-or-text>'
   ```
2. Copy the script's stdout **verbatim** into the visible assistant response.
3. Put it in a `text` code fence so spaces and Unicode block alignment are
   preserved.
4. Tell the user what the QR code links to.

Example response shape:

````markdown
Scan this directly from the screen:

```text
<verbatim output from scripts/pi-dispaly-qr-code>
```

It links to <destination>.
````

## Direct terminal use

If the user is sitting at the Pi terminal, they can run:

```sh
scripts/pi-dispaly-qr-code 'https://www.digikey.com/en/products/detail/adafruit-industries-llc/1988/7241480'
```

The script prints only the QR code. It is designed for a **dark terminal
background**: full and half blocks form the light QR areas, while spaces allow
the dark terminal background to form the dark QR modules.

## Dependency

The helper requires `qrencode`:

```sh
sudo apt-get install qrencode
```

## Troubleshooting

- If the QR looks stretched or broken, do not wrap or reflow the lines. Paste
  the output exactly as produced.
- If the terminal or chat uses a light background, the contrast may be wrong;
  use the PNG fallback below or test with the phone camera before relying on it.
- Very long URLs produce dense QR codes. Prefer a shorter canonical product or
  search URL when one is known.
- The QR must include the quiet-zone border. Do not remove the solid-looking
  outer rows/columns.

## PNG fallback

Use a PNG only when the user explicitly wants an image file or when terminal
rendering fails:

```sh
qrencode -o /tmp/link-qr.png -s 8 -m 2 '<url-or-text>'
```

The older general-purpose example is `scripts/qrencode-example.sh`.
