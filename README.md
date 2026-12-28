# Stack'd Glance

A small app for Mac and Windows that reminds you to rest your eyes. After every 20 minutes at the
screen, a soft glow appears around the edges and a small card counts 20 seconds while you look into the
distance. It waits for calls and presentations. There is no account, and nothing leaves the computer.

> **Not open source.** © 2026 Stack'd Development Studio. All rights reserved. No licence to use,
> copy or redistribute the code is granted.
>
> The fonts in the look page are not ours: Inter (© 2016 The Inter Project Authors) and Manrope
> (© 2019 The Manrope Project Authors), both under the
> [SIL Open Font License](https://openfontlicense.org).

**Now: phases 1 and 2**, the real app with everything unlocked for testing. Nothing is in the stores yet.

- [docs/prd.md](docs/prd.md): what the app does, and why
- [docs/glance-look.html](docs/glance-look.html): how it looks, light and dark. Download it and open it in a browser
- `src`: the card, the panel and the settings. Every word is in `src/text.en.json`
- `src-tauri/src`: the app. `engine.rs` holds the timing rules, `platform` what differs between Windows and the Mac
- `src-tauri/mac/glance.swift`: the Mac's own part
- `probe`: the small test apps of phase 0

Build it with Node 24, Rust, and Microsoft's C++ tools or Xcode:

```
npm ci
npm test
npx tauri build
```

The rules are tested with `cargo test` in `src-tauri`. A test build (`npx tauri build --debug`) can shorten minutes to
seconds (`GLANCE_FAST=60`), open one screen (`GLANCE_SHOW=card`), use its own folder (`GLANCE_DIR`) and take made-up
signals from a file (`GLANCE_RAW`).

GitHub builds and checks every push: `test/windows.ps1` clicks the card with a real mouse, `test/rest.ps1` measures the
finished app while nothing is shown, and `test/mac.sh` opens every screen inside Apple's sandbox.

Stack'd Glance is not a medical app. If your eyes keep hurting, see an optician or a doctor.
