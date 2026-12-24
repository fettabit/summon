# summon

summon is a keyboard-driven app launcher and file search for Windows 11 written in Rust. You will be able to launch installed apps, MS Store/Xbox apps and Steam games; find files and folders by name; open a folder in the terminal with Neovim. 

## Status

As of today only the matcher function exists, there's no window, and it can't launch anything yet. The matcher function can match letters in order, reject letters out of order, it can ignore upper and lower case, rank adjacent letters higher, and rank word starts higher. This is the foundation of the app launcher.

### What doesn't exist yet

summon will automatically start when you log into Windows every time, sit in the background at 0% CPU while hidden. To invoke, press Alt+Space and a small window will pop up, it will look similar to Raycast (compact ui) and Spotlight search (macOS) window pop ups. Then, start typing for your app or file and watch the live search as you type.

## Planned for v1

The app will be able to:

- Open installed apps
- Open Microsoft Store, Xbox games, Steam games
- Find files and folders by name
- Open a folder in the terminal with Neovim

Out of scope:

- Extensions
- Themes
- Settings UI
- Clipboard history
- Calculator
- Web search
- AI
- Search inside file contents

## Development

Use:

- `cargo fmt`: format all bin and lib files of the current crate
- `cargo clippy -- -D warnings`: check code for common mistakes and make all warning errors so nothing gets passed
- `cargo test`: runs the tests


