//! A saved journey is selected by its local invitation file. The title never
//! reads the file or displays its contents. Only the deliberate Open action
//! passes a path to the session; editing, switching tabs and pasting are inert.
use super::*;

const LIMIT: usize = 1024;

fn path(text: &str) -> Option<&str> {
    let raw = text.trim();
    let raw = raw
        .strip_prefix('"')
        .and_then(|p| p.strip_suffix('"'))
        .unwrap_or(raw);
    if raw.len() > LIMIT
        || raw
            .chars()
            .any(|c| c.is_control() || matches!(c, '{' | '}' | '"' | '<' | '>' | '|'))
        || raw.contains("://")
        || raw.starts_with("//")
        || raw.starts_with(r"\\")
        || !raw
            .get(raw.len().saturating_sub(5)..)?
            .eq_ignore_ascii_case(".json")
        || raw.rsplit(['/', '\\']).next()?.len() <= 5
    {
        return None;
    }
    Some(raw)
}

fn summary(text: &str) -> String {
    if text.is_empty() {
        return "Paste or type the file path".to_owned();
    }
    if let Some(name) = path(text).and_then(|p| p.rsplit(['/', '\\']).next()) {
        return name.to_owned();
    }
    // The user may accidentally paste the file contents. Never echo them.
    format!(
        "{} characters   ·   waiting for .json",
        text.chars().count()
    )
}

fn paste(menu: &mut Menu) {
    let Some(clipboard) = macroquad::miniquad::window::clipboard_get() else {
        menu.error = "No file path on the clipboard.".into();
        return;
    };
    let Some(file) = path(&clipboard) else {
        menu.error = "Copy the local .json path, not the invitation text.".into();
        return;
    };
    menu.error.clear();
    menu.invite_path = file.to_owned();
    menu.field = None;
}

pub(super) fn draw(menu: &mut Menu, u: Layout, pane: Rect, interactive: bool) -> Click {
    let mut out = Click::default();
    let x = pane.x + 24.;
    let y = pane.y;
    let width = pane.w - 48.;
    let compact = u.k < 0.85;
    let size = if compact { 17. } else { 14. };
    let file = Rect::new(x, y + 268., width, 51.);
    let paste_button = Rect::new(x, y + 327., width * 0.61, 36.);
    let clear_button = Rect::new(
        paste_button.right() + 7.,
        paste_button.y,
        width - paste_button.w - 7.,
        36.,
    );
    let mut open = false;
    if interactive {
        let ctrl = is_key_down(KeyCode::LeftControl)
            || is_key_down(KeyCode::RightControl)
            || is_key_down(KeyCode::LeftSuper)
            || is_key_down(KeyCode::RightSuper);
        let enter = is_key_pressed(KeyCode::Enter);
        if u.clicked(file) {
            menu.field = Some(Field::InvitePath);
        } else if is_key_pressed(KeyCode::Tab) {
            menu.field = menu.field.is_none().then_some(Field::InvitePath);
        }
        let active = menu.field == Some(Field::InvitePath);
        if u.clicked(paste_button) || (active && ctrl && is_key_pressed(KeyCode::V)) {
            paste(menu);
        } else if u.clicked(clear_button) || (active && ctrl && is_key_pressed(KeyCode::A)) {
            menu.invite_path.clear();
            menu.error.clear();
            menu.field = Some(Field::InvitePath);
        } else if active {
            if is_key_pressed(KeyCode::Backspace) {
                menu.invite_path.pop();
                menu.error.clear();
            }
            while let Some(ch) = get_char_pressed() {
                if !ctrl && !ch.is_control() && menu.invite_path.len() + ch.len_utf8() <= LIMIT {
                    menu.invite_path.push(ch);
                    menu.error.clear();
                }
            }
            if is_key_pressed(KeyCode::Escape) || enter {
                menu.field = None;
            }
        } else {
            open = enter;
        }
        while get_char_pressed().is_some() {}
    }
    u.serif("A place in your host’s world", x, y + 179., 24., PAPER);
    for (i, line) in [
        "Use the .json file your host gave you.",
        "Your character and school come from that file.",
    ]
    .into_iter()
    .enumerate()
    {
        u.typefit(line, x, y + 208. + i as f32 * 23., width, size, DULL);
    }
    let active = menu.field == Some(Field::InvitePath);
    u.fill(file, if active { RAISED } else { SURFACE });
    border(u, file, if active { ACCENT } else { LINE });
    u.text(
        "INVITATION FILE",
        x + 13.,
        file.y + 17.,
        if compact { 14. } else { 11. },
        GOLD,
    );
    u.typefit(
        &summary(&menu.invite_path),
        x + 13.,
        file.y + 40.,
        width - 26.,
        size,
        PAPER,
    );
    button(
        u,
        paste_button,
        "Paste path",
        "CTRL + V",
        false,
        interactive,
    );
    button(
        u,
        clear_button,
        "Clear",
        "",
        false,
        interactive && !menu.invite_path.is_empty(),
    );
    let hint = if active {
        "Enter finishes editing. Open to connect."
    } else if path(&menu.invite_path).is_some() {
        "Path selected. Open only files you trust."
    } else {
        "Tab to edit. Copy the path, not the contents."
    };
    u.typefit(
        hint,
        x,
        y + 391.,
        width,
        size,
        if active { ACCENT } else { DULL },
    );
    u.rule(x, y + 412., width);
    u.typefit(
        "The host saves your progress.",
        x,
        y + 443.,
        width,
        size,
        ACCENT,
    );
    open |= button(
        u,
        Rect::new(x, y + 466., width, 48.),
        "Open invitation",
        "ENTER",
        true,
        interactive,
    );
    if open {
        if let Some(file) = path(&menu.invite_path) {
            match Session::invited(file) {
                Ok(session) => {
                    menu.invite_path.clear();
                    menu.error.clear();
                    menu.field = None;
                    out.session = Some(session);
                }
                Err(message) => menu.error = message,
            }
        } else {
            menu.error = "Choose a local invitation file ending in .json.".into();
            menu.field = Some(Field::InvitePath);
        }
    }
    let half = (width - 5.) * 0.5;
    if button(
        u,
        Rect::new(x, y + 534., half, 33.),
        "Display",
        "F10",
        false,
        interactive,
    ) {
        out.overlay = Some(Overlay::Settings);
    }
    if button(
        u,
        Rect::new(x + half + 5., y + 534., half, 33.),
        "Field guide",
        "F1",
        false,
        interactive,
    ) {
        out.overlay = Some(Overlay::Controls);
    }
    if !menu.error.is_empty() {
        u.two_lines(&menu.error, x, y + 592., width, size, WARN);
    } else {
        u.typefit(
            "Keep this file private. Never post it in chat.",
            x,
            y + 597.,
            width,
            size,
            MUTED,
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_local_quoted_and_unicode_paths_without_echoing_folders_or_contents() {
        let file = r#""C:\Games\Lantern Vale\荷.json""#;
        assert_eq!(path(file), Some(r"C:\Games\Lantern Vale\荷.json"));
        assert_eq!(summary(file), "荷.json");
        assert_eq!(path(" /home/user/旅.JSON "), Some("/home/user/旅.JSON"));
        for bad in [
            "",
            ".json",
            "C:\\temp\\",
            "some text",
            "untrusted://path/file.json",
            r"\\host\share\file.json",
            "{\"hidden\":true}",
            "a\nb.json",
        ] {
            assert_eq!(path(bad), None);
            assert!(!summary(bad).contains("hidden"));
        }
    }
}
