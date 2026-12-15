# Overvault's fork of Arke

[Arke](https://github.com/Koimsurai/Arke) with a way to work without tabs and finer control of the sidebar. Every preference it adds starts at upstream's behavior.

## Tabs and windows

- **No tabs.** *Settings › Tabs and windows › Tab position › Off* hides the tab strips and gives each open or restored tab its own window, split panes staying together; Settings gets a single window of its own.
- **Window titles.** *Tabs and windows › Show Arke in window titles* can be turned off.

## Mouse

- **Middle click on release.** *Browsing › Act on middle button release* acts when the button is released, and cancels if the pointer has moved away.

## Sidebar

- **Recent folders.** *Sidebar and Home › Recent folders in the sidebar* adds a section with the folders visited last that aren't favorites.

## Build and update

The fork publishes no builds, workflow artifacts included, the condition on which [TRADEMARK.md](TRADEMARK.md) lets it keep Arke's name. The `tabless` branch sits on upstream's newest release, candidates included. Build it with that release, as its tag without the `v`, in the version, and the release's channel, which brings its notes into What's new:

```powershell
$env:ARKE_VERSION = '<upstream release>+tabless.<n>'
$env:ARKE_CHANNEL = 'rc' # 'stable' on a final release
cargo build --locked --release -p arke-app --bin arke
```

`target\release\arke.exe` runs from any folder, like upstream's portable download. It never updates itself, so upstream releases can't replace it: `ARKE_RELEASES_REPO` is ignored, and *Settings › About and updates* has neither the update card nor the download route. Update by building again.
