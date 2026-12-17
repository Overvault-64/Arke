// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Move complete tabs into their own windows after the opening action has finished populating them.

use std::time::Instant;

use gpui::{App, AppContext as _, Context, Window, WindowBounds};

use super::{SettingsStore, Tab, Workspace};

fn options(window: &Window, focus: bool, cx: &mut App) -> gpui::WindowOptions {
    let bounds = WindowBounds::Windowed(window.window_bounds().get_bounds());
    let bounds = crate::window_place::clear_of_open_windows(bounds, cx);
    crate::app_windows::window_options(bounds, window.display(cx).map(|d| d.id()), focus, cx)
}

impl Workspace {
    /// Settings changes and session restoration keep the active tab in the current window.
    pub(super) fn arrange_windows(&self, window: &Window, cx: &mut Context<Self>) {
        let store = SettingsStore::global(cx);
        let s = &store.read(cx).settings;
        if !s.tabs_enabled() && (self.tabs.len() > 1 || self.pages.settings.is_some()) {
            cx.defer_in(window, |this, window, cx| {
                this.separate_tabs(this.tabs[this.active].id, false, window, cx);
            });
        }
    }

    /// New tabs keep their opener here. Do this after the caller has set up the page, selection,
    /// split panes and final active tab. A failed window creation leaves its tab intact. `focus`:
    /// the windows take the foreground, the active tab's last.
    pub(super) fn separate_tabs(
        &mut self,
        keep: u64,
        focus: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if SettingsStore::global(cx).read(cx).settings.tabs_enabled() {
            return;
        }
        // The two sides of a window that had its tabs on top stay together, as a split tab.
        self.settle_tabs(cx);
        self.detach_settings(window, cx);
        if self.tabs.len() < 2 {
            return;
        }
        let active = self.tabs[self.active].id;
        let keep = if self.tabs.iter().any(|t| t.id == keep) {
            keep
        } else {
            active
        };
        let mut ids: Vec<_> = self
            .tabs
            .iter()
            .map(|t| t.id)
            .filter(|id| *id != keep)
            .collect();
        ids.sort_by_key(|id| *id == active);
        for id in ids {
            let Some(ix) = self.tabs.iter().position(|tab| tab.id == id) else {
                continue;
            };
            let options = options(window, focus, cx);
            let opened = cx.open_window(options, |new_window, cx| {
                if let Some(hwnd) = crate::shell::window_ref(new_window) {
                    crate::platform::sys::label_app_window(hwnd);
                }
                let tab = self.tabs.remove(ix);
                self.saved.part_from(id);
                if self.active > ix || self.active == self.tabs.len() {
                    self.active = self.active.saturating_sub(1);
                }
                cx.new(|cx| {
                    Self::with_first(
                        self.services.clone(),
                        false,
                        None,
                        true,
                        Instant::now(),
                        new_window,
                        cx,
                        |dest, win, cx| dest.receive_tab(tab, self, win, cx),
                    )
                })
            });
            if let Err(error) = opened {
                log::error!("cannot open a window for a tab: {error:#}");
                break;
            }
        }
        self.focus_active(window, cx);
        cx.notify();
    }

    fn receive_tab(
        &mut self,
        mut tab: Tab,
        source: &mut Self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for pane in &mut tab.panes {
            pane.view
                .update(cx, |view, cx| view.bind_window(window, cx));
            pane.events = Self::pane_events(&pane.view, window, cx);
            let id = pane.view.entity_id();
            let pages = &mut source.pages;
            if let Some(ix) = pages.homes.iter().position(|p| p.owner.view == id) {
                let mut home = pages.homes.remove(ix);
                home.events = cx.subscribe_in(&home.view, window, Self::on_home_event);
                self.pages.homes.push(home);
            }
            if let Some(mut page) = pages.recycle.take_if(|p| p.owner.view == id) {
                page.view.update(cx, |page, _| page.bind_window(window));
                page.events = cx.subscribe_in(&page.view, window, Self::on_recycle_event);
                self.pages.recycle = Some(page);
            }
            if let Some(mut page) = pages.welcome.take_if(|p| p.owner.view == id) {
                page.view
                    .update(cx, |page, cx| page.bind_window(window, cx));
                page.events = cx.subscribe_in(&page.view, window, Self::on_welcome_event);
                self.pages.welcome = Some(page);
            }
            if let Some(mut page) = pages.whats_new.take_if(|p| p.owner.view == id) {
                page.bind_window(window, cx);
                self.pages.whats_new = Some(page);
            }
        }
        let views: Vec<_> = tab.panes.iter().map(|pane| pane.view.clone()).collect();
        self.tabs.push(tab);
        self.focus_active(window, cx);
        for view in views {
            view.update(cx, |view, cx| view.rebind_tag_list(window, cx));
        }
    }
}
