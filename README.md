# P-Rust examples

Apps built with [P-Rust](https://github.com/Yagiz243/p-rust), a framework to write one app in Rust and run it on Android, iPhone, the web, Windows, macOS and Linux.

The apps speak French for now.

| Example | What it shows | Try it |
|---|---|---|
| [`counter`](counter) | The smallest app | [Web](https://raw.githack.com/Yagiz243/p-rust-examples/main/web/counter.html) · [Android](https://github.com/Yagiz243/p-rust-examples/releases/download/demo/compteur.apk) |
| [`todo`](todo) | A list, a detail page, themes, saved data | [Web](https://raw.githack.com/Yagiz243/p-rust-examples/main/web/todo.html) · [Android](https://github.com/Yagiz243/p-rust-examples/releases/download/demo/taches.apk) |
| [`booking`](booking) | A form: lists, dates, slider, checkboxes | [Web](https://raw.githack.com/Yagiz243/p-rust-examples/main/web/booking.html) · [Android](https://github.com/Yagiz243/p-rust-examples/releases/download/demo/formulaire.apk) · [Windows](https://github.com/Yagiz243/p-rust-examples/releases/download/demo/Voyage.exe) |
| [`phone`](phone) | Photos, notifications, location, sharing | [Web](https://raw.githack.com/Yagiz243/p-rust-examples/main/web/phone.html) · [Android](https://github.com/Yagiz243/p-rust-examples/releases/download/demo/telephone.apk) |
| [`shop`](shop) | A market: catalogue, favourites, cart, orders | [Web](https://raw.githack.com/Yagiz243/p-rust-examples/main/web/shop.html) · [Android](https://github.com/Yagiz243/p-rust-examples/releases/download/demo/wenze.apk) · [Windows](https://github.com/Yagiz243/p-rust-examples/releases/download/demo/Wenze.exe) · [Mac](https://github.com/Yagiz243/p-rust-examples/releases/download/demo/Wenze-mac.zip) |
| [`showcase`](showcase) | A social feed: stories, full-screen videos, calendar, map, messages | [Web](https://raw.githack.com/Yagiz243/p-rust-examples/main/web/showcase.html) · [Mac](https://github.com/Yagiz243/p-rust-examples/releases/download/demo/Vitrine-mac.zip) |
| [`notes`](notes) | An app and its Rust server, with accounts | On your computer |
| [`chat`](chat) | A real-time chat and its Rust server | [Android](https://github.com/Yagiz243/p-rust-examples/releases/download/demo/palabre.apk) · [Windows](https://github.com/Yagiz243/p-rust-examples/releases/download/demo/Palabre.exe) |

Products and prices are made up, and nothing is paid or delivered. Do not use a real password.

## Run an example

Install [Rust](https://rustup.rs), then:

```
cargo install --git https://github.com/Yagiz243/p-rust p-rust-cli
git clone https://github.com/Yagiz243/p-rust-examples
cd p-rust-examples/todo
p-rust run web
```

Replace `web` with `android`, `ios`, `windows`, `mac` or `linux`.

## Run the chat

Start the server from the root of this repository:

```
cargo run -p discussion-serveur
```

Then open http://localhost:3002 in two browsers. Phone numbers are not checked by SMS: this is a demo, not a public service.

To put it online with its database, you can use a [Render](https://render.com) account:

[![Deploy to Render](https://render.com/images/deploy-to-render-button.svg)](https://render.com/deploy?repo=https://github.com/Yagiz243/p-rust-examples)

## In this repository

- `accounts`: sign-up and sign-in, shared by the servers
- `tests`: scripts that use the apps on Android, iPhone, Windows and Mac
- `web`: the web demos, ready to open

## License

[MIT](LICENSE)
