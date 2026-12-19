//! Separate practice instances never overwrite campaign progress.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Activity {
    Court,
    Road,
}

pub(crate) fn draw(focus: usize, active: Option<Activity>, campaign_waiting: bool) -> Intent {
    let u = Layout::screen();
    draw_rectangle(0., 0., screen_width(), screen_height(), Color::new(0.012, 0.022, 0.02, 0.75));
    let r = u.fit(542., 443.);
    shell::panel(u, r);
    let x = r.x + 24.;
    let w = r.w - 48.;
    shell::header(
        u, x, r.y, w, "LANTERN VALE  /  OFFLINE", "Activities",
        "Practice with AI. Your saved adventure is kept separate.",
    );
    for (row, (mode, title, detail)) in [
        (Activity::Court, "Bot Court Arena", "15 AI opponents · free-for-all · respawn in 3 seconds"),
        (Activity::Road, "Living Road", "20 AI travelers · watch deliveries and raider fights"),
    ].into_iter().enumerate() {
        let y = r.y + 130. + row as f32 * 82.;
        let current = active == Some(mode);
        let action = if current { "IN SESSION" } else { "PLAY" };
        if u.cmd(Rect::new(x, y, w, 39.), title, action, row == focus, !current)
            || (!current && row == focus && is_key_pressed(KeyCode::Enter))
        {
            return Intent::Activity(mode);
        }
        u.typefit(detail, x + 11., y + 57., w - 22., 13., DULL);
    }
    u.typefit("Local AI only. No matchmaking, online rank, or campaign rewards.",
        x, r.y + 311., w, 12., DULL);
    let close = if active.is_some() { "Keep playing" } else { "Close activities" };
    if u.cmd(Rect::new(x, r.y + 326., w, 36.), close, "ESC", focus == 2, true)
        || (focus == 2 && is_key_pressed(KeyCode::Enter))
    {
        return Intent::Close;
    }
    if active.is_some() {
        let caption = if campaign_waiting { "Return to adventure" } else { "Return to main menu" };
        if u.cmd(Rect::new(x, r.y + 372., w, 38.), caption, "", focus == 3, true)
            || (focus == 3 && is_key_pressed(KeyCode::Enter))
        {
            return Intent::ReturnFromActivity;
        }
    }
    Intent::None
}
