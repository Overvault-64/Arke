// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! The Recent folders section: the folders visited last that aren't favorites, newest first
//! (`Settings::sidebar_recent_folders`). Each row opens its folder like a tree row and takes files
//! dropped on it; its menu is a folder's plus "Remove from recent folders". The current folder's
//! row is highlighted while no folder tree of the sidebar draws that folder, so one row is.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui::{
    AnyElement, ClickEvent, Context, MouseButton, MouseDownEvent, SharedString, div, prelude::*,
};

use super::menu::MenuFor;
use super::sections::{section_id, section_rule};
use super::tree::{child_name, row_look, tree_label};
use super::{FileDropTarget as _, Sidebar, SidebarEvent};
use crate::a11y::A11yExt as _;
use crate::explorer::drop_policy::Role;
use crate::explorer::{DropPlace, kind_icon};
use crate::settings::SidebarSection;
use crate::theme;
use crate::workspace::Tooltip;
use crate::workspace::sidebar_keys::NavRow;
use arke_core::filetype::FileKind;

impl Sidebar {
    /// The section's heading and, while it isn't collapsed, its rows. Nothing while there is no
    /// folder to list. `rule`: it is right under the tabs; `here`: the folder whose row is
    /// highlighted.
    pub(super) fn render_recent(
        &self,
        folders: &[PathBuf],
        here: Option<&Path>,
        (collapsed, rule): (bool, bool),
        items: &mut Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) {
        if folders.is_empty() {
            return;
        }
        let section = SidebarSection::RecentFolders;
        if rule {
            items.push(section_rule(section_id(section).0));
        }
        items.push(
            self.section_header(section, collapsed, Vec::new(), cx)
                .into_any_element(),
        );
        if collapsed {
            return;
        }
        let start = items.len();
        for (ix, path) in folders.iter().enumerate() {
            let here = here.is_some_and(|h| arke_core::path::same(h, path));
            items.push(self.recent_row(ix, path, here, cx));
        }
        self.drop_in(section, items, start);
    }

    /// One folder's row, lined up with the favorites' folders: the room of a chevron, as nothing
    /// opens under it. `here`: it is the highlighted current folder, as a tree row draws it.
    fn recent_row(&self, ix: usize, path: &Path, here: bool, cx: &mut Context<Self>) -> AnyElement {
        let label = child_name(path);
        let key = SharedString::from(format!("recent-{}", path.display()));
        let shared: Rc<Path> = Rc::from(path);
        let (open, middle, menu, tip) = (
            Rc::clone(&shared),
            Rc::clone(&shared),
            Rc::clone(&shared),
            SharedString::from(path.display().to_string()),
        );
        let drops = DropPlace::folder(
            Rc::clone(&shared),
            Role::Tree { children: false },
            crate::spring::Target::Workspace(self.workspace.clone()),
        )
        .key(key.clone());
        let row = div()
            .id(key.clone())
            .a11y_lazy(gpui::Role::TreeItem, {
                let label = label.clone();
                move || label
            })
            .debug_selector(move || format!("recent-row-{ix}"))
            .aria_level(0)
            .when(here, |d| d.aria_selected(true))
            .relative()
            .h(theme::h_row_side())
            .flex()
            .flex_none()
            .items_center()
            .gap(theme::s_4())
            .pl(theme::s_4())
            .pr(theme::s_8())
            .rounded(theme::r_8())
            .cursor_pointer()
            .when(here, |d| {
                let glide = &self.places_glide;
                d.when(!glide.moving(), |d| d.bg(theme::selection()))
                    .child(glide.mark(row_look()))
            })
            .when(!here, |d| d.hover(|s| s.bg(theme::wash())))
            .child(div().size(theme::s_20()).flex_none())
            .child(kind_icon(FileKind::Folder, theme::icon()))
            .child(tree_label(label, None))
            .tooltip(move |_, cx| cx.new(|_| Tooltip(tip.clone())).into())
            .with_file_drop(drops, cx)
            .on_click(cx.listener(move |_, e: &ClickEvent, _, cx| {
                // One open per click, however many clicks: a second one would reload it.
                if e.click_count() <= 1 {
                    cx.emit(SidebarEvent::Open {
                        path: open.to_path_buf(),
                        modifiers: e.modifiers(),
                    });
                }
            }))
            .on_mouse_down(
                MouseButton::Middle,
                crate::press_guard::middle(cx.listener(move |_, e: &MouseDownEvent, _, cx| {
                    cx.emit(SidebarEvent::OpenMiddle {
                        path: middle.to_path_buf(),
                        modifiers: e.modifiers,
                    });
                })),
            )
            .on_mouse_down(
                MouseButton::Right,
                self.on_window(move |this, e: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    let items = this.folder_menu(&menu, MenuFor::Recent, cx);
                    this.open_folder_menu(e.position, items, false, window, cx);
                }),
            );
        let at = shared;
        self.nav_row(
            row,
            key,
            here,
            move || {
                let open = Rc::clone(&at);
                let menu = Rc::clone(&at);
                NavRow {
                    depth: 1,
                    expanded: None,
                    open: Rc::new(move |this, window, cx| {
                        this.open_clicked(
                            open.to_path_buf(),
                            gpui::Modifiers::default(),
                            window,
                            cx,
                        );
                    }),
                    expand: None,
                    menu: Some(Rc::new(move |this, cx| {
                        this.folder_menu(&menu, MenuFor::Recent, cx)
                    })),
                    pin: None,
                    section: None,
                }
            },
            self.workspace.clone(),
        )
        .into_any_element()
    }
}
