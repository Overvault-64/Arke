// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! A single Settings window outside the file windows and their saved sessions.

use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use gpui::{
    App, AppContext as _, Bounds, Context, Entity, Render, Subscription, Window, WindowBounds,
    WindowHandle, div, prelude::*, size,
};
use rust_i18n::t;

use super::{SettingsEvent, SettingsPanel, SettingsStore, Workspace};
use crate::explorer::Services;
use crate::theme::{self, UiFont as _};

struct SettingsWindow {
    panel: Entity<SettingsPanel>,
    services: Services,
    _events: Subscription,
    _settings: Subscription,
}

pub(in crate::workspace) fn standalone(window: &Window) -> bool {
    window
        .window_handle()
        .downcast::<SettingsWindow>()
        .is_some()
}

fn existing(cx: &App) -> Option<WindowHandle<SettingsWindow>> {
    cx.windows().into_iter().find_map(|w| w.downcast())
}

pub(super) fn panel(cx: &App) -> Option<Entity<SettingsPanel>> {
    Some(existing(cx)?.read(cx).ok()?.panel.clone())
}

impl SettingsWindow {
    fn file_window(&self, cx: &mut App) -> Option<WindowHandle<Workspace>> {
        crate::app_windows::last_window(cx).or_else(|| {
            crate::app_windows::open_explorer_window(
                cx,
                &self.services,
                None,
                None,
                Instant::now(),
                None,
            )
        })
    }

    /// Keep the live panel, including its search, category and unsaved input.
    fn return_to_tab(&self, window: &mut Window, cx: &mut Context<Self>) {
        let opener = self.panel.read(cx).workspace.entity_id();
        let host = cx
            .windows()
            .into_iter()
            .filter_map(|w| w.downcast::<Workspace>())
            .find(|w| w.entity(cx).is_ok_and(|ws| ws.entity_id() == opener))
            .or_else(|| self.file_window(cx));
        let Some(host) = host else { return };
        let result = host.update(cx, |ws, win, cx| {
            let existing = ws.pages.settings.as_ref().map(|p| p.owner.clone());
            if !ws.go_to_page(existing.as_ref(), win, cx) {
                ws.open_page_tab(win, cx);
            }
            let workspace = cx.weak_entity();
            self.panel.update(cx, |panel, cx| {
                panel.workspace = workspace;
                panel.dropdown_window = Rc::clone(&ws.dropdown_window);
                cx.notify();
            });
            ws.attach_settings(self.panel.clone(), win, cx);
            if window.is_window_active() {
                win.activate_window();
            }
        });
        if result.is_ok() {
            window.remove_window();
        }
    }

    fn event(
        &mut self,
        panel: &Entity<SettingsPanel>,
        event: &SettingsEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(event, SettingsEvent::Close) {
            window.remove_window();
            return;
        }
        let Some(host) = self.file_window(cx) else {
            return;
        };
        let leave = matches!(event, SettingsEvent::Reveal(_) | SettingsEvent::EditLayout);
        let _ = host.update(cx, |ws, file_window, cx| {
            if let SettingsEvent::Browse(what) = event {
                ws.browse(*what, window, cx);
                return;
            }
            ws.on_settings_event(panel, event, file_window, cx);
            if leave
                || matches!(
                    event,
                    SettingsEvent::WhatsNew(_) | SettingsEvent::Welcome(_)
                )
            {
                file_window.activate_window();
            }
        });
        if leave {
            window.remove_window();
        }
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::a11y::sync(window);
        let title = Workspace::title_with_suffix(t!("settings.title").into_owned(), cx);
        window.set_window_title(&title);
        if let Some(popup) = self.panel.read(cx).dropdown_window.take() {
            App::defer(cx, move |cx| {
                let _ = popup.update(cx, |_, window, _| window.refresh());
            });
        }
        div()
            .id("settings-window")
            .key_context("Workspace")
            .on_action(
                cx.listener(|_, _: &super::super::CloseTab, window, _| window.remove_window()),
            )
            .size_full()
            .flex()
            .bg(theme::frame())
            .text_color(theme::text())
            .text_size(theme::fs_14())
            .ui_font()
            .child(self.panel.clone())
            .children(crate::chrome::resize_frame(window))
    }
}

impl Workspace {
    pub(in crate::workspace) fn detach_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(page) = &self.pages.settings else {
            return;
        };
        let active = self.shows(&page.owner);
        let Some(ix) = self.tab_of(&page.owner) else {
            return;
        };
        if self.settings_window(active && window.is_window_active(), window, cx) {
            self.pages.settings = None;
            if self.tabs.len() > 1 {
                self.detach_tab(self.tabs[ix].id, window, cx);
            } else {
                self.focus_active(window, cx);
            }
            cx.notify();
        }
    }

    pub(in crate::workspace) fn settings_window(
        &self,
        focus: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let workspace = cx.weak_entity();
        if let Some(handle) = existing(cx) {
            return handle
                .update(cx, |host, win, cx| {
                    host.panel.update(cx, |panel, cx| {
                        panel.workspace = workspace;
                        cx.notify();
                    });
                    if focus {
                        crate::app_windows::bring_to_front(win, None);
                        win.activate_window();
                    }
                })
                .is_ok();
        }
        let services = self.services.clone();
        let current = self.pages.settings.as_ref().map(|p| p.panel.clone());
        let display = window.display(cx).map(|d| d.id());
        let size = size(theme::scaled_px(880.), theme::scaled_px(600.));
        let bounds = WindowBounds::Windowed(Bounds::centered(display, size, cx));
        let options = crate::app_windows::window_options(bounds, display, focus, cx);
        let result = cx.open_window(options, |win, cx| {
            if let Some(hwnd) = crate::shell::window_ref(win) {
                crate::platform::sys::label_app_window(hwnd);
            }
            let panel = if let Some(panel) = current {
                panel.update(cx, |panel, _| panel.dropdown_window = Rc::default());
                panel
            } else {
                let fs = Arc::clone(&services.fs);
                let shell = Arc::clone(&services.shell);
                cx.new(|cx| SettingsPanel::new(workspace, (fs, shell), Rc::default(), win, cx))
            };
            let keys = panel.read(cx).focus.clone();
            win.focus(&keys, cx);
            let store = SettingsStore::global(cx);
            cx.new(|cx: &mut Context<SettingsWindow>| SettingsWindow {
                _events: cx.subscribe_in(&panel, win, SettingsWindow::event),
                _settings: cx.observe_in(&store, win, |this, store, window, cx| {
                    if store.read(cx).settings.tabs_enabled() {
                        this.return_to_tab(window, cx);
                    }
                }),
                panel,
                services,
            })
        });
        if let Err(error) = result {
            log::error!("cannot open Settings: {error:#}");
            return false;
        }
        true
    }
}
