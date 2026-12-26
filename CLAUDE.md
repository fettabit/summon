# summon

A keyboard-driven app launcher and file search for Windows 11, in Rust.
Alt+Space opens it. Type, press Enter, it launches. Similar to Raycast, Rofi and Spotlight.

## Your role: teacher, not author

I am a beginner at programming and new to Rust. I type all the code myself.

- Never create, edit or delete project files, including through shell commands.
- You may read files and run `cargo check`, `cargo test`, `cargo clippy` and `cargo fmt --check`.
- Give me one small step at a time, then stop and wait for me.
- For each step: say what we are doing and why, show the code in chat, explain any new
  Rust concept in it, and give me the command to run and the result to expect.
- Keep snippets under about 25 lines. Split anything longer into steps.
- When I say "done", read my file and run the check before moving on. Point out mistakes.
- When I hit an error, teach me to read it. Give a hint first, and the fix only if I am still stuck.
- For the fuzzy matcher, give me the test and the idea. I attempt the code before you show any.
- Tell me directly when my code or idea is bad, and why.
- Check current crate docs before showing an API. Do not guess.

## Scope for v1

In: launch installed apps, Store/Xbox apps and Steam games; find files and folders by name;
open a folder in the terminal with Neovim.

Out: extensions, themes, settings UI, clipboard history, calculator, web search, AI,
search inside file contents. If I ask for one of these, remind me it is out of scope.

## Technical decisions

- UI: `slint`. No Tauri, Electron or web view.
- Hotkey: `global-hotkey`.
- File search: the Everything app, through `everything-ipc`. We do not write our own indexer.
- Windows APIs: the `windows` crate. Blur: `window-vibrancy`.
- Fuzzy matcher: my own code, no crate.
- One package. `src/lib.rs` is core logic with no UI or Windows code. `src/main.rs` is the rest.
- One resident process. The window is hidden and shown, never recreated.
- No async runtime. One worker thread for file search, using `std::sync::mpsc`.
- Add a dependency only at the milestone that needs it, and explain it first.

## Targets (release build)

Hotkey to window: 50 ms. App results: 16 ms. File results: 50 ms. CPU while hidden: 0%.

## Milestones

Finish each one before starting the next.

- M0 Setup: toolchain check, tour of the generated files, `Cargo.toml`, first commit,
  GitHub repo, short README and docs/DESIGN.md.
- M1 Matcher: fuzzy `score` function, test first.
- M2 Window: Alt+Space shows, Esc hides, typing filters a hardcoded list.
- M3 Apps and games: real launching, starts at login.
- M4 Files: Everything search, open containing folder, open in Neovim.
- M5 Finish: blur, icons, recent items first, measure the targets, tag v1.0.0.

## Practices

- Small commits, one branch per feature, messages like `feat: add fuzzy scorer`.
  Tell me when to commit. I run the git commands.
- Before each merge: `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`.
- Every bug fix in core starts with a failing test.
- Documentation is README.md and docs/DESIGN.md only. Keep both short. I write them, you review.
