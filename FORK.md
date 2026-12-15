# Overvault's fork of Arke

[Arke](https://github.com/Koimsurai/Arke) with a way to work without tabs and finer control of the sidebar and toolbar. Every preference it adds starts at upstream's behavior.

## Tabs and windows

- **No tabs.** *Settings › Tabs and windows › Tab position › Off* hides the tab strips and gives each open or restored tab its own window, split panes staying together; Settings gets a single window of its own.
- **Window titles.** *Tabs and windows › Show Arke in window titles* can be turned off.

## Mouse

- **Middle click on release.** *Browsing › Act on middle button release* acts when the button is released, and cancels if the pointer has moved away.

## Sidebar and toolbar

- **Recent folders.** *Sidebar and Home › Recent folders in the sidebar* adds a section with the folders visited last that aren't favorites.
- **Buttons before the path bar.** The pane bar's buttons can go before Up and the path bar: from a button's menu, with Shift+Alt and an arrow key past the last button facing the path bar, or by dragging one across the path box in the layout editor.

## Install and update

Run the [Overvault workflow](.github/workflows/overvault.yml) on the `overvault` branch and download its artifact: an x64 `arke.exe` that runs from any folder, like upstream's portable download. The build has no update feed, so upstream releases never replace it: update by running the workflow again.
