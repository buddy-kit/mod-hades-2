use super::*;
use crate::{model::Screen, plans::label};
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Transport {
    next: Option<Instant>,
    fast: bool,
    view: View,
    pub(super) jump: bool,
    marks: BTreeSet<usize>,
    error: bool,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
enum View {
    #[default]
    Key,
    Offers,
    Marks,
    All,
}
const VIEWS: [(View, &str); 4] = [
    (View::Key, "Key"),
    (View::Offers, "Offers"),
    (View::Marks, "Marks"),
    (View::All, "All"),
];

pub(crate) fn clock(seconds: Option<u32>) -> String {
    seconds.map_or("—".into(), |s| format!("{}:{:02}", s / 60, s % 60))
}

fn event(n: &Night, prev: Option<&Night>) -> (String, Color32) {
    let before = prev.and_then(|v| v.live.as_ref());
    let now = n.live.as_ref();
    if !matches!(n.outcome.as_str(), "Checkpoint" | "Observed" | "") {
        return (n.outcome.clone(), GOLD);
    }
    if let Some(old) = prev {
        let spent = n
            .spent_total
            .zip(old.spent_total)
            .map(|(a, b)| a.saturating_sub(b))
            .or_else(|| {
                n.defiance
                    .zip(old.defiance)
                    .map(|(a, b)| b[0].saturating_sub(a[0]))
            });
        if let Some(k) = spent.filter(|v| *v > 0) {
            return (format!("Death Defiance  ×{k}"), GOLD);
        }
        if let Some(l) = now
            && !l.last_pick.is_empty()
            && l.picks > before.map_or(old.screens.len() as u32, |v| v.picks)
        {
            return (format!("Picked · {}", label(&l.last_pick)), MINT);
        }
        if n.screens.len() > old.screens.len()
            && before.is_none_or(|l| n.screens.len() > l.picks as usize)
            && let Some(pick) = n.screens.last().and_then(Screen::pick)
        {
            return (format!("Picked · {}", label(&pick.id)), MINT);
        }
    }
    if let Some(p) = now.and_then(|s| s.prompt.as_ref()) {
        if before
            .and_then(|s| s.rolls)
            .zip(now.and_then(|s| s.rolls))
            .is_some_and(|(a, b)| a > b)
        {
            return (format!("Reroll · {}", p.title()), LILAC);
        }
        return (p.title().into(), LILAC);
    }
    if let Some(depth) = n.depth
        && prev.is_none_or(|o| o.depth != n.depth)
    {
        return (format!("Room {depth}"), IVORY);
    }
    if let Some((a, b)) = before.and_then(|s| s.gold).zip(now.and_then(|s| s.gold))
        && a != b
    {
        return (format!("{:+} gold", i64::from(b) - i64::from(a)), GOLD);
    }
    if let Some((a, b)) = prev.and_then(|o| o.health).zip(n.health)
        && a != b
    {
        return (format!("Health  {}/{}", b[0], b[1]), IVORY);
    }
    if let Some((old, current)) = prev.and_then(|p| p.combat.as_ref()).zip(n.combat.as_ref()) {
        let delta = current.total() - old.total();
        if delta > 0.0 {
            return (format!("{delta:.0} damage dealt"), MINT);
        }
    }
    if let Some(reward) = &n.reward {
        return (reward.clone(), MUTED);
    }
    (
        if n.live.is_some() {
            "Room update"
        } else {
            "Checkpoint"
        }
        .into(),
        MUTED,
    )
}

// Keep decisions made during a paused game clock reachable.
fn positions(rows: &[Night]) -> Vec<f32> {
    let mut time = 0;
    let mut offsets = vec![];
    let mut x = 0.;
    for (i, n) in rows.iter().enumerate() {
        let next = n.seconds.unwrap_or(time).max(time);
        if i > 0 {
            x += (next - time).max(1) as f32;
        }
        offsets.push(x);
        time = next;
    }
    for v in &mut offsets {
        *v /= x.max(1.);
    }
    offsets
}

fn prompt(n: &Night) -> Option<&crate::live::Prompt> {
    n.live.as_ref()?.prompt.as_ref()
}

pub(super) fn default_screen(n: &Night) -> usize {
    if prompt(n).is_some() {
        n.screens.len()
    } else {
        n.screens.len().saturating_sub(1)
    }
}

fn same_offer(a: &Night, b: &Night) -> bool {
    a.number == b.number
        && a.depth == b.depth
        && a.live.as_ref().and_then(|l| l.rolls) == b.live.as_ref().and_then(|l| l.rolls)
        && prompt(a).zip(prompt(b)).is_some_and(|(x, y)| {
            x.decision.kind == y.decision.kind
                && x.decision.options == y.decision.options
                && x.decision.prices == y.decision.prices
                && x.health_costs == y.health_costs
        })
}

impl Connections {
    // Menus can be re-emitted while the game is paused, including on the pick event.
    fn offer_start(&self, i: usize) -> bool {
        let n = &self.frames[i];
        if prompt(n).is_none() {
            return false;
        }
        // A save checkpoint can land between two samples of the same open menu.
        let previous = self.frames[..i]
            .iter()
            .rev()
            .take_while(|r| r.number == n.number && r.depth == n.depth)
            .find(|r| r.live.is_some());
        previous.is_none_or(|prev| !same_offer(prev, n))
    }
    fn visible_event(&self, i: usize) -> bool {
        let Some(n) = self.frames.get(i) else {
            return false;
        };
        let marked = self.transport.marks.contains(&i);
        match self.transport.view {
            View::Offers => self.offer_start(i),
            View::Marks => marked,
            View::All => true,
            View::Key => {
                if i == 0 || i + 1 == self.frames.len() || marked || self.offer_start(i) {
                    return true;
                }
                let old = &self.frames[i - 1];
                old.depth != n.depth
                    || old.screens.len() < n.screens.len()
                    || old
                        .spent_total
                        .zip(n.spent_total)
                        .is_some_and(|(a, b)| b > a)
                    || old.defiance.zip(n.defiance).is_some_and(|(a, b)| a != b)
                    || old
                        .health
                        .zip(n.health)
                        .is_some_and(|(a, b)| (a[0] <= a[1] / 3) != (b[0] <= b[1] / 3))
                    || old
                        .live
                        .as_ref()
                        .zip(n.live.as_ref())
                        .is_some_and(|(a, b)| {
                            a.picks < b.picks || a.gold.zip(b.gold).is_some_and(|(x, y)| x > y)
                        })
            }
        }
    }
    pub fn cycle_view(&mut self) {
        let i = VIEWS
            .iter()
            .position(|v| v.0 == self.transport.view)
            .unwrap();
        self.transport.view = VIEWS[(i + 1) % VIEWS.len()].0;
        self.transport.jump = true;
    }
    pub fn view_label(&self) -> &'static str {
        VIEWS.iter().find(|v| v.0 == self.transport.view).unwrap().1
    }
    fn adjacent(&self, by: isize, predicate: impl Fn(usize) -> bool) -> Option<usize> {
        let at = self.index();
        if by < 0 {
            (0..at).rev().find(|&i| predicate(i))
        } else {
            ((at + 1)..self.frames.len()).find(|&i| predicate(i))
        }
    }
    pub fn step_room(&mut self, by: isize, screen: &mut usize) {
        let to = self.adjacent(by, |i| {
            i == 0 || self.frames[i].depth != self.frames[i - 1].depth
        });
        if to.is_some() {
            self.seek(to, screen)
        }
    }
    pub fn step_offer(&mut self, by: isize, screen: &mut usize) {
        let to = self.adjacent(by, |i| self.offer_start(i));
        if to.is_some() {
            self.seek(to, screen);
        }
    }
    // Only the matching post-choice event can annotate an archived menu. Never use it to rank.
    pub(crate) fn pick_badge(&self) -> Option<usize> {
        let at = self.index();
        let current = self.frames.get(at)?;
        let menu = prompt(current)?;
        if !matches!(
            menu.decision.kind,
            crate::advisor::Kind::Boon | crate::advisor::Kind::Hammer | crate::advisor::Kind::Pom
        ) {
            return None;
        }
        let archived = self
            .active
            .as_ref()?
            .extension()
            .is_some_and(|e| e == "archive");
        let after = if archived {
            (at + 1..self.frames.len()).find(|&i| {
                let frame = &self.frames[i];
                frame.number != current.number
                    || frame.depth != current.depth
                    || frame.live.as_ref().is_some_and(|s| {
                        !same_offer(current, frame)
                            || current.live.as_ref().is_none_or(|l| l.picks != s.picks)
                    })
            })
        } else {
            None
        };
        for i in [Some(at), after].into_iter().flatten() {
            if i == 0 {
                continue;
            }
            let n = &self.frames[i];
            let previous = if i == at {
                &self.frames[i - 1]
            } else {
                current
            };
            if !same_offer(previous, n)
                && !(i > at
                    && previous.number == n.number
                    && previous.depth == n.depth
                    && prompt(n).is_none()
                    && n.live.is_some())
            {
                continue;
            }
            let Some((prev, live)) = previous.live.as_ref().zip(n.live.as_ref()) else {
                continue;
            };
            if prev.picks.checked_add(1) == Some(live.picks) {
                let mut matching = menu.decision.options.iter().enumerate().filter(|(_, o)| {
                    !o.blocked
                        && (o.id == live.last_pick
                            || o.details.get("Curse") == Some(&live.last_pick))
                });
                let (index, _) = matching.next()?;
                return matching.next().is_none().then_some(index);
            }
        }
        None
    }

    pub(crate) fn prior_menu(&self, index: usize, screen: &Screen) -> Option<&crate::live::Prompt> {
        if self.save_history || self.active.is_none() {
            return None;
        }
        let depth = screen.room?;
        let night = self.frames.get(self.index())?.number;
        let menu = self
            .frames
            .get(..=self.index())?
            .iter()
            .rev()
            .find_map(|frame| {
                let live = frame.live.as_ref()?;
                let p = live.prompt.as_ref()?;
                (frame.number == night
                    && frame.depth == Some(depth)
                    && live.picks as usize == index
                    && p.decision.kind == crate::replay::kind(&screen.giver))
                .then_some(p)
            })?;
        let rows = &menu.decision.options;
        (rows.len() == screen.options.len()
            && rows.iter().zip(&screen.options).all(|(a, b)| {
                a.id == b.id
                    // Saves may promote even unselected rows. Preserve the observed rarity.
                    && (a.rarity == b.rarity || screen.pick().is_some()
                        && rows.iter().filter(|o|o.id==a.id).count()==1)
                    && a.replaces == b.replaces
                    && a.blocked == b.blocked
            }))
        .then_some(menu)
    }
    pub(crate) fn room_damage(&self) -> Option<(f64, Option<f64>)> {
        if self.active.is_none() || self.save_history {
            return None;
        }
        let i = self.index();
        let n = self.frames.get(i)?;
        let end = n.combat.as_ref()?;
        let start = self.frames[..=i]
            .iter()
            .rev()
            .take_while(|r| r.depth == n.depth && r.number == n.number)
            .filter_map(|r| r.combat.as_ref())
            .last()?;
        let dealt = end.total() - start.total();
        let taken = end
            .damage()
            .zip(start.damage())
            .map(|(e, s)| e - s)
            .filter(|n| *n >= 0.);
        (dealt > 0. || taken.is_some_and(|n| n > 0.)).then_some((dealt.max(0.), taken))
    }
    pub(super) fn index(&self) -> usize {
        let end = self.frames.len().saturating_sub(1);
        self.cursor.unwrap_or(end).min(end)
    }
    pub(super) fn seek(&mut self, where_to: Option<usize>, screen: &mut usize) {
        self.cursor = where_to;
        if where_to.is_some() {
            self.pinned = true;
        }
        self.transport.jump = true;
        self.transport.next = None;
        if let Some(n) = self.frames.get(self.index()) {
            *screen = default_screen(n);
        }
    }
    pub fn step_event(&mut self, by: isize, screen: &mut usize) {
        if self.frames.is_empty() {
            return;
        }
        for _ in 0..by.unsigned_abs() {
            let Some(at) = self.adjacent(by, |i| self.visible_event(i)) else {
                break;
            };
            self.seek(Some(at), screen);
        }
    }
    pub fn follow(&mut self, screen: &mut usize) {
        self.seek(None, screen);
    }
    fn bookmarks(&self) -> Option<PathBuf> {
        let id = self.active.as_ref()?.file_stem()?;
        Some(
            paths::data()
                .ok()?
                .join("bookmarks")
                .join(id)
                .with_extension("json"),
        )
    }
    pub(super) fn restore_marks(&mut self) {
        self.transport = Transport {
            jump: true,
            ..Default::default()
        };
        if let Some(path) = self.bookmarks()
            && path.metadata().is_ok_and(|m| m.len() <= 4096)
            && let Ok(raw) = fs::read(path)
        {
            self.transport.marks = serde_json::from_slice(&raw).unwrap_or_default();
        }
    }
    pub fn mark(&mut self) {
        if self.frames.is_empty() {
            return;
        }
        let Some(path) = self.bookmarks() else { return };
        let i = self.index();
        let mut marks = self.transport.marks.clone();
        if !marks.insert(i) {
            marks.remove(&i);
        }
        let save = || -> anyhow::Result<()> {
            let dir = path.parent().unwrap();
            fs::create_dir_all(dir)?;
            let tmp = tempfile::NamedTempFile::new_in(dir)?;
            serde_json::to_writer(&tmp, &marks)?;
            tmp.persist(&path)?;
            Ok(())
        };
        self.transport.error = save().is_err();
        if !self.transport.error {
            self.transport.marks = marks;
        }
    }
    pub fn events(&mut self, ui: &mut Ui, screen: &mut usize) {
        super::super::history::paper(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().button_padding = vec2(6., 3.);
                for (view, name) in VIEWS {
                    if ui
                        .selectable_label(self.transport.view == view, name)
                        .clicked()
                    {
                        self.transport.view = view;
                        self.transport.jump = true;
                    }
                }
            });
            self.event_rows(ui, screen)
        });
    }
    fn event_rows(&mut self, ui: &mut Ui, screen: &mut usize) {
        let at = self.index();
        let jump = std::mem::take(&mut self.transport.jump);
        let mut next = None;
        let focus = (0..=at).rev().find(|&i| self.visible_event(i));
        ScrollArea::vertical()
            .id_salt(("events", self.transport.view))
            .animated(false)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.;
                let mut empty = true;
                for (i, n) in self.frames.iter().enumerate() {
                    if !self.visible_event(i) {
                        continue;
                    }
                    empty = false;
                    let menu = prompt(n).filter(|_| self.offer_start(i));
                    let (r, response) = ui.allocate_exact_size(
                        vec2(ui.available_width(), if menu.is_some() { 50. } else { 32. }),
                        Sense::click(),
                    );
                    if jump && Some(i) == focus {
                        response.scroll_to_me(Some(Align::Center));
                    }
                    if response.clicked() {
                        next = Some(i);
                    }
                    if !ui.is_rect_visible(r) {
                        continue;
                    }
                    let (name, color) = event(n, i.checked_sub(1).map(|j| &self.frames[j]));
                    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
                    if i == at || response.hovered() {
                        p.rect_filled(r, 4., if i == at { JADE } else { PANEL });
                    }
                    p.circle_filled(
                        r.left_center() + vec2(8., 0.),
                        if self.transport.marks.contains(&i) {
                            5.
                        } else {
                            2.5
                        },
                        if self.transport.marks.contains(&i) {
                            GOLD
                        } else {
                            color
                        },
                    );
                    p.text(
                        r.left_center() + vec2(18., 0.),
                        Align2::LEFT_CENTER,
                        clock(n.seconds),
                        bold(14.),
                        MUTED,
                    );
                    p.text(
                        r.left_center() + vec2(68., if menu.is_some() { -9. } else { 0. }),
                        Align2::LEFT_CENTER,
                        &name,
                        bold(15.),
                        color,
                    );
                    if let Some(menu) = menu {
                        let suggested = menu
                            .best
                            .as_ref()
                            .and_then(|a| menu.decision.options.get(a.index));
                        let detail = suggested.map_or_else(
                            || format!("{} offered", menu.decision.options.len()),
                            |o| format!("Suggest · {}", label(&o.id)),
                        );
                        p.text(
                            r.left_center() + vec2(68., 10.),
                            Align2::LEFT_CENTER,
                            detail,
                            bold(13.),
                            if suggested.is_some() { GOLD } else { MUTED },
                        );
                        response.on_hover_text(
                            menu.decision
                                .options
                                .iter()
                                .map(|o| label(&o.id))
                                .collect::<Vec<_>>()
                                .join("\n"),
                        );
                    } else {
                        response.on_hover_text(name);
                    }
                }
                if empty {
                    ui.colored_label(
                        MUTED,
                        match self.transport.view {
                            View::Marks => "Mark an event to find it here.",
                            View::Offers => "No recorded offers",
                            _ => "No recorded events",
                        },
                    );
                }
            });
        if next.is_some() {
            self.seek(next, screen);
        }
    }

    fn play(&mut self, screen: &mut usize) {
        if self.transport.next.take().is_none() {
            let i = if self.index() + 1 == self.frames.len() {
                0
            } else {
                self.index()
            };
            self.seek(Some(i), screen);
            self.schedule();
        }
    }
    fn schedule(&mut self) {
        let i = self.index();
        if let Some(after) = self.frames.get(i + 1) {
            let dt = after
                .seconds
                .zip(self.frames[i].seconds)
                .map_or(1, |(b, a)| b.saturating_sub(a))
                .clamp(1, 5);
            self.transport.next = Some(
                Instant::now()
                    + Duration::from_millis(
                        u64::from(dt) * if self.transport.fast { 250 } else { 1000 },
                    ),
            );
        }
    }
    pub(super) fn timeline(&mut self, ui: &mut Ui, screen: &mut usize) -> usize {
        ui.spacing_mut().button_padding = vec2(7., 3.);
        ui.spacing_mut().item_spacing = vec2(6., 3.);
        let end = self.frames.len() - 1;
        if !ui.ctx().wants_keyboard_input() && !Popup::is_any_open(ui.ctx()) {
            let pressed = |key| ui.input(|s| s.key_pressed(key));
            if pressed(Key::ArrowLeft) {
                self.seek(Some(self.index().saturating_sub(1)), screen);
            }
            if pressed(Key::ArrowRight) {
                self.seek(Some((self.index() + 1).min(end)), screen);
            }
            if pressed(Key::PageUp) {
                self.step_offer(-1, screen);
            }
            if pressed(Key::PageDown) {
                self.step_offer(1, screen);
            }
            if pressed(Key::Home) {
                self.seek(Some(0), screen);
            }
            if pressed(Key::End) {
                self.follow(screen);
            }
            if pressed(Key::Space) {
                self.play(screen);
            }
            if pressed(Key::M) {
                self.mark();
            }
        }
        if let Some(next) = self.transport.next
            && next <= Instant::now()
        {
            self.seek(Some((self.index() + 1).min(end)), screen);
            self.schedule();
        }
        let at = self.index();
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(clock(self.frames[at].seconds))
                    .font(bold(20.))
                    .color(GOLD),
            );
            ui.label(format!("/ {}", clock(self.frames[end].seconds)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .button(if self.transport.marks.contains(&at) {
                        "Unmark"
                    } else {
                        "Mark"
                    })
                    .on_hover_text("Bookmark this event · M")
                    .clicked()
                {
                    self.mark();
                }
                ui.add(
                    Label::new(
                        RichText::new(format!("Event {} of {}", at + 1, end + 1))
                            .size(14.)
                            .color(MUTED),
                    )
                    .truncate(),
                );
            });
        });
        if self.transport.error {
            ui.colored_label(GOLD, "Bookmark could not be saved");
        }
        let (r, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 30.), Sense::click_and_drag());
        let positions = positions(&self.frames);
        let track = r.shrink2(vec2(7., 0.));
        let point = |i: usize| track.left_center() + vec2(track.width() * positions[i], 0.);
        let p = ui.painter();
        p.line_segment(
            [track.left_center(), track.right_center()],
            Stroke::new(3_f32, LINE),
        );
        p.line_segment([point(0), point(at)], Stroke::new(3_f32, MINT));
        for (i, n) in self.frames.iter().enumerate() {
            let mark = self.transport.marks.contains(&i);
            let (_, color) = event(n, i.checked_sub(1).map(|j| &self.frames[j]));
            p.circle_filled(point(i), 3., color);
            if mark {
                p.circle_filled(point(i) - vec2(0., 10.), 3., GOLD);
            }
        }
        p.circle_filled(point(at), 7., INK);
        p.circle_stroke(point(at), 6., Stroke::new(2_f32, MINT));
        if let Some(pos) = response
            .interact_pointer_pos()
            .or_else(|| response.hover_pos())
        {
            let i = (0..=end)
                .min_by(|&a, &b| {
                    (point(a).x - pos.x)
                        .abs()
                        .total_cmp(&(point(b).x - pos.x).abs())
                })
                .unwrap();
            if response.clicked() || response.dragged() {
                self.seek(Some(i), screen);
            }
            let n = &self.frames[i];
            response.on_hover_text(format!(
                "{}   {}",
                clock(n.seconds),
                event(n, i.checked_sub(1).map(|j| &self.frames[j])).0
            ));
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    self.adjacent(-1, |i| self.visible_event(i)).is_some(),
                    Button::new("‹ Earlier"),
                )
                .clicked()
            {
                self.step_event(-1, screen);
            }
            if ui
                .add_enabled(
                    end > 0,
                    Button::new(if self.transport.next.is_some() {
                        "Pause"
                    } else {
                        "Play"
                    }),
                )
                .on_hover_text("Replay events · waits capped at five seconds")
                .clicked()
            {
                self.play(screen);
            }
            if ui
                .button(if self.transport.fast { "4×" } else { "1×" })
                .clicked()
            {
                self.transport.fast = !self.transport.fast;
            }
            if ui
                .add_enabled(
                    self.adjacent(1, |i| self.visible_event(i)).is_some(),
                    Button::new("Later ›"),
                )
                .clicked()
            {
                self.step_event(1, screen);
            }
            if ui
                .selectable_label(self.cursor.is_none(), "Follow latest")
                .clicked()
            {
                self.follow(screen);
            }
        });
        if self.transport.next.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
        self.index()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::State;

    fn frames() -> Vec<Night> {
        let mut f = Night {
            number: 278,
            depth: Some(6),
            seconds: Some(106),
            outcome: "Checkpoint".into(),
            defiance: Some([3, 3]),
            ..Default::default()
        };
        let mut rows = vec![f.clone()];
        f.defiance = Some([1, 3]);
        f.live = Some(State {
            room: "F_MiniBoss01".into(),
            ..Default::default()
        });
        rows.push(f.clone());
        f.seconds = Some(114);
        rows.push(f);
        rows
    }

    #[test]
    fn filter_steps_skip_samples_but_keep_rooms_bookmarks_and_critical_health() {
        let mut c = Connections::default();
        for (depth, hp) in [(1, 100), (1, 95), (1, 27), (2, 27), (2, 23), (2, 17)] {
            c.frames.push(Night {
                depth: Some(depth),
                health: Some([hp, 100]),
                ..Default::default()
            });
        }
        let mut screen = 0;
        c.step_event(-1, &mut screen);
        assert_eq!(c.index(), 3);
        c.step_event(-1, &mut screen);
        assert_eq!(c.index(), 2);
        c.step_room(1, &mut screen);
        assert_eq!(c.index(), 3);
        c.cycle_view();
        c.step_event(-1, &mut screen);
        assert_eq!(c.index(), 3);
        c.transport.marks.insert(1);
        c.cycle_view();
        c.step_event(-1, &mut screen);
        assert_eq!(c.index(), 1);
        c.cycle_view();
        c.step_event(1, &mut screen);
        assert_eq!(c.index(), 2);
    }
    #[test]
    fn paused_clock_and_older_files() {
        let rows = frames();
        let times = positions(&rows);
        assert!(times[0] < times[1] && times[1] < times[2]);
        assert_eq!(event(&rows[1], Some(&rows[0])).0, "Death Defiance  ×2");
        assert_eq!(positions(&[Night::default()]), [0.]);
        assert!(positions(&[]).is_empty());
    }
    #[test]
    fn live_rollover_keeps_paused_event_and_follow_resumes() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let root = recordings::library(dir.path()).originals;
        fs::create_dir_all(&root)?;
        let live = root.join("night-sample12.jsonl");
        fs::write(&live, [])?;
        let mut c = Connections::default();
        c.scan_library(dir.path());
        c.frames = frames();
        let mut screen = 0;
        c.step_event(-1, &mut screen);
        assert_eq!(c.index(), 1);
        fs::rename(&live, live.with_extension("archive"))?;
        c.scan_library(dir.path());
        assert_eq!(c.index(), 1);
        c.follow(&mut screen);
        assert_eq!(c.index(), 2);
        c.play(&mut screen);
        assert_eq!(c.index(), 0);
        assert!(c.transport.next.is_some());
        c.step_event(50, &mut screen);
        assert_eq!(c.index(), 2);
        assert!(c.transport.next.is_none());
        Ok(())
    }
    #[test]
    fn timeline_and_list_accept_narrow_and_wide_sizes() {
        let mut c = Connections {
            frames: frames(),
            ..Default::default()
        };
        for (w, h) in [(480., 320.), (720., 412.), (1280., 800.)] {
            let ctx = Context::default();
            setup(&ctx);
            let frame = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, h))),
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        let mut screen = 0;
                        assert_eq!(c.timeline(ui, &mut screen), 2);
                        c.events(ui, &mut screen);
                        assert!(ui.min_rect().width() <= w);
                    });
                },
            );
            assert!(!frame.shapes.is_empty());
        }
    }
}

#[test]
fn recorded_menu_requires_prior_matching_rows() {
    let (p, _) = crate::bridge::parse(
        "1|8|boon|24/80|TorchDetonateAspect|ZeusWeaponBoon,Rare,,0|ZeusManaBoon,Common,,0",
    )
    .unwrap();
    let mut screen = Screen {
        giver: "ZeusUpgrade".into(),
        room: Some(2),
        options: p.decision.options.clone(),
    };
    screen.options[0].chosen = Some(true);
    let menu = Night {
        depth: Some(2),
        live: Some(crate::live::State {
            prompt: Some(p.clone()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let mut c = Connections {
        active: Some("night-sample12.archive".into()),
        frames: vec![Night::default(), menu],
        cursor: Some(0),
        ..Default::default()
    };
    assert!(c.prior_menu(0, &screen).is_none());
    c.cursor = None;
    assert_eq!(c.prior_menu(0, &screen), Some(&p));
    assert!(c.prior_menu(1, &screen).is_none());
    screen.options[1].chosen = Some(false);
    screen.options[0].rarity = "Heroic".into();
    assert_eq!(c.prior_menu(0, &screen), Some(&p));
    screen.options[0].blocked = true;
    assert!(c.prior_menu(0, &screen).is_none());
    screen.options[0].blocked = false;
    screen.options.reverse();
    assert!(c.prior_menu(0, &screen).is_none());
}

#[test]
fn offer_navigation_groups_picks_and_preserves_rerolls() {
    let (p, _) = crate::bridge::parse(
        "1|8|boon|24/80|TorchDetonateAspect|ZeusWeaponBoon,Rare,,0|ZeusManaBoon,Common,,0",
    )
    .unwrap();
    let offer = Night {
        depth: Some(2),
        live: Some(crate::live::State {
            prompt: Some(p),
            rolls: Some(2),
            ..Default::default()
        }),
        ..Default::default()
    };
    let mut reroll = offer.clone();
    let state = reroll.live.as_mut().unwrap();
    state.rolls = Some(1);
    state.prompt.as_mut().unwrap().decision.options.reverse();
    let mut pick = reroll.clone();
    let state = pick.live.as_mut().unwrap();
    state.picks = 1;
    state.last_pick = "ZeusWeaponBoon".into();
    let mut c = Connections {
        active: Some("night-sample12.archive".into()),
        frames: vec![
            Night::default(),
            offer.clone(),
            offer,
            reroll,
            pick,
            Night::default(),
        ],
        cursor: Some(0),
        ..Default::default()
    };
    let mut screen = 0;
    c.step_offer(1, &mut screen);
    assert_eq!(c.index(), 1);
    assert_eq!(c.pick_badge(), None);
    c.step_offer(1, &mut screen);
    assert_eq!(c.index(), 3);
    assert_eq!(c.pick_badge(), Some(1));
    c.frames.insert(4, c.frames[3].clone());
    assert_eq!(c.pick_badge(), Some(1));
    c.frames.remove(4);
    c.active = Some("night-sample12.jsonl".into());
    assert_eq!(c.pick_badge(), None);
    c.step_event(1, &mut screen);
    assert_eq!(c.pick_badge(), Some(1));
    let checkpoint = Night {
        depth: Some(2),
        screens: vec![Screen {
            giver: "ZeusUpgrade".into(),
            room: Some(2),
            options: vec![crate::model::Offer {
                id: "ZeusWeaponBoon".into(),
                chosen: Some(true),
                ..Default::default()
            }],
        }],
        ..Default::default()
    };
    assert_eq!(event(&checkpoint, Some(&c.frames[4])).0, "Checkpoint");
    c.follow(&mut screen);
    c.step_offer(-1, &mut screen);
    assert_eq!(c.index(), 3);
    c.step_offer(-1, &mut screen);
    assert_eq!(c.index(), 1);
}
