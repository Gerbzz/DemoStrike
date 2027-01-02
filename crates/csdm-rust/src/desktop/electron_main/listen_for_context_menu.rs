// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/listen-for-context-menu.ts

//! Builds the right-click context menu for the main desktop webview based on edit flags and link state.

use serde::{Deserialize, Serialize};

use crate::desktop::types::{I18nCatalog, MenuAction, MenuItemDescriptor, MenuItemRole};

/// Edit capabilities reported by the webview at the right-click location.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditFlags {
    pub can_cut: bool,
    pub can_copy: bool,
    pub can_paste: bool,
    pub can_delete: bool,
}

/// Context menu trigger parameters mirroring Electron's `ContextMenuParams`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextMenuParams {
    pub edit_flags: EditFlags,
    pub is_editable: bool,
    pub link_text: String,
    pub link_url: String,
}

/// Clipboard bookmark payload written when the user clicks "Copy link".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardBookmark {
    pub title: String,
    pub url: String,
}

/// Returns `true` for internal app links (`file://...` or `http(s)://localhost...`),
/// which cannot meaningfully be opened outside the desktop app.
pub fn is_app_page_link(link_url: &str) -> bool {
    let trimmed = link_url.trim();
    if trimmed.is_empty() {
        return false;
    }

    let Some((scheme, rest)) = trimmed.split_once(':') else {
        return false;
    };
    let scheme_lower = scheme.to_ascii_lowercase();
    if scheme_lower == "file" {
        return true;
    }

    if let Some(after_slashes) = rest.strip_prefix("//") {
        let authority = after_slashes
            .split(['/', '?', '#'])
            .next()
            .unwrap_or_default();
        // Strip optional userinfo@ and :port
        let host_port = authority
            .rsplit_once('@')
            .map_or(authority, |(_, hp)| hp);
        let host = host_port
            .split_once(':')
            .map_or(host_port, |(h, _)| h);
        return host.eq_ignore_ascii_case("localhost");
    }

    false
}

/// Build the context menu descriptor list for `params`, matching `listen-for-context-menu.ts`.
pub fn build_context_menu_items(
    params: &ContextMenuParams,
    catalog: &I18nCatalog,
) -> Vec<MenuItemDescriptor> {
    let mut items = Vec::new();

    // Copying links to app pages is useless as they can't be opened outside of the app.
    if !params.link_url.is_empty() && !is_app_page_link(&params.link_url) {
        items.push(
            MenuItemDescriptor::item(
                catalog.t("contextMenu.copyLink", "Copy link"),
                Some("contextMenu.copyLink"),
            )
            .with_id("copyLink")
            .with_action(MenuAction::CopyLink {
                url: params.link_url.clone(),
                title: params.link_text.clone(),
            }),
        );
    }

    if params.edit_flags.can_cut {
        items.push(
            MenuItemDescriptor::item(
                catalog.t("contextMenu.cut", "Cut"),
                Some("contextMenu.cut"),
            )
            .with_role(MenuItemRole::Cut)
            .with_accelerator("CommandOrControl+X"),
        );
    }

    if params.edit_flags.can_copy {
        items.push(
            MenuItemDescriptor::item(
                catalog.t("contextMenu.copy", "Copy"),
                Some("contextMenu.copy"),
            )
            .with_role(MenuItemRole::Copy)
            .with_accelerator("CommandOrControl+C"),
        );
    }

    if params.is_editable && params.edit_flags.can_paste {
        items.push(
            MenuItemDescriptor::item(
                catalog.t("contextMenu.paste", "Paste"),
                Some("contextMenu.paste"),
            )
            .with_role(MenuItemRole::Paste)
            .with_accelerator("CommandOrControl+V"),
        );
    }

    if params.edit_flags.can_delete {
        items.push(MenuItemDescriptor::separator());
        items.push(
            MenuItemDescriptor::item(
                catalog.t("contextMenu.delete", "Delete"),
                Some("contextMenu.delete"),
            )
            .with_role(MenuItemRole::Delete),
        );
    }

    items
}
