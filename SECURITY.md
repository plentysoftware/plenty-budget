# Security and privacy

Plenty Budget is built on one rule: **your data is yours.** This page says exactly what that means, so you (or anyone)
can check it against the code.

## What it promises

- **No ads, no analytics, no tracking, no crash reporting, no account.** The app contains no advertising or
  analytics libraries and never talks to Plenty Apps or anyone else on its own.
- **Your data stays on the phone**, in the app's private storage, which other apps can't read.
- **No accidental cloud copies.** Android's cloud backup and device-to-device copy are switched off for the app
  (`allowBackup="false"` and `dataExtractionRules` excluding everything), so nothing ends up in Google's cloud.
  You move data yourself with *Move your data*, or through your own Plenty Connect server.
- **Encrypted when it leaves.** To a Plenty Connect server: every request is signed with a key made in the phone's
  hardware keystore (it can't be copied out), and the content is encrypted (P-256 key agreement, HKDF-SHA256,
  AES-256-GCM) to the server's key, which the phone checks against the fingerprint in the QR code. To another
  phone: encrypted with a one-time key that's only in the QR code, and only to a phone on the same Wi-Fi.
- **No plain http on the internet.** http:// is only used for addresses on your own network (192.168..., 10...,
  .local, Tailscale); anything going out to the internet must be https.
- **App lock**: fingerprint, PIN or pattern (Settings, Privacy and security). PINs and patterns are stored as a
  salted PBKDF2-SHA256 hash, not the PIN itself.
- **Hide from screenshots**: keeps the app out of screenshots, screen recordings and the recent-apps preview.
- **Your other phone** (Other ways to sync): paired once by QR code, with a six-digit code both phones show;
  everything between the two phones is encrypted with keys only they have, and only over your own Wi-Fi. A sync
  folder's file is locked with your backup password (or its own). Accounts kept on this phone only never go.
- **No bank, no card, no open banking**, ever. There is no code in the app that could talk to one.
- **Receipts are read on the phone.** The text reader runs on the device with no network; the text read
  from a receipt never leaves the phone. The photo is kept (switch it off with Keep receipt photos in Settings, under Budget). It goes
  anywhere only in your own backups and, if you join Plenty Connect, to your own server, where it is sealed and only you can open it.
  The raw text (which can hold shop numbers and card digits) never leaves the phone at all.
- **Nothing personal in logs.** Amounts, shop names and notes are never written to a log or a crash note.
- **Money screens stay private** when App lock or Hide from screenshots is on: they are kept out of screenshots,
  screen recordings and the recent-apps preview.
- **Backups and exports are locked** when a backup password is set. A plain CSV is not locked, and Budget warns you
  before it writes one.
- **Only the permissions it needs**, each explained when it's asked for (Settings, Permissions).
- **Settings files never hold secrets**: saving your settings to a file leaves out PINs, keys, tokens, passwords
  and server addresses.

## What it can't protect against

- Someone who has your unlocked phone, or a phone that's rooted or has malware with full access.
- What happens to data after you send it somewhere yourself (a file you share, an account you add).
- Your Plenty Connect server can read the household's data (that's how its web page shows it). It's encrypted on
  the server's disk, so a copied disk or backup can't be read without its key. See plenty-connect's SECURITY.md.

## Reporting a problem

Found a way to get at someone's data, or anything else that weakens the promises below? Please tell us privately
first: open a [security advisory](https://github.com/plentysoftware/plenty-budget/security/advisories/new) on this repo
(only the maintainers can see it). Say what you found and how to repeat it. You'll get an answer within a week,
and credit in the release notes if you'd like it.

Please don't open a public issue for security problems until they're fixed.
