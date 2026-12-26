# Design

This doc will say how summon is built and why.

## Structure

`src/lib.rs` holds the logic for the app. It can never contain code for launching apps or anything that draws to the screen like the code for the window. 

`src/main.rs` will hold basically everything that is not main logic of the app and everything that draws to the window or screen. For example, Alt+Space shows the window, Esc hides it, launching an app or game, starting at login, and asking the Everything app for files. Today `src/main.rs` only holds a basic Hello World function that prints to the terminal. 

They are kept apart so that debugging is easier. Keeping the two together would introduce unnecessary complexity since everything would have an extra step, like every test would need a window open. Having them separate is perfect because we can explicitly test our main logic before writing any window code, then at least when we run into errors later on we can *mostly* rule out the main logic.

## Matcher

`score` takes two pieces of text: `query`, which is what you type, like "ff", and `candidate`, which is the app name being checked, like "firefox". It returns `Some` with a number when every letter of `query` is found in order in `candidate`, and a higher number means a better match. Each matched letter gets 1 point, plus 1 if it starts a word, and plus 2 if the letter right before it in `candidate` also matched. It returns `None` when the letters of `query` are not all in order or are not in the `candidate`.

## Technical decisions

- **Slint window**: Tauri and Electron use web browsers which add memory and startup time. better keep it minimal and just draw it without a browser.

- **Everything app for file search**: this app saves me from having to write my own indexer. It costs me an extra program that has to be installed and running; more resource use. 

- **My own fuzzy matcher**: really to learn how to code in rust and ive always wanted my own app launcher with the matcher part from scratch

- **One process that stays running**: app starts on windows login, we keep it running and hide it in the background. On invocation we show a window that already exists. Ultimately giving us fast performance while aiming to keep the target at 50ms. While not in use, the app stays in memory all the time. 

## Known limits

`score` always takes the first match it reaches and never goes back to look for a better one. For example, "sc" in "Task Scheduler" uses the s in "Task", so it gets 2 points instead of 5. I am leaving this for now because a fix would mean i would have to make score try every possible match just to keep the best one, giving more code, making it harder to follow, and just overall adding additional complexity to the app when i vowed to make it minimal. 

Additionally, leaving it also means some apps will rank lower than they should, I dont have a real app list yet not until Milestone 3, therefore its hard to tell if a user would ever notice. 
