//! Common date navigation for the history and energy report.

use crate::text::{language, t};
pub use mrw_time::zurich;
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Span { Day, Week, Month, Year, Range }

impl Span {
    pub fn days(self) -> Option<i64> {
        match self { Self::Day => Some(1), Self::Week => Some(7), Self::Month => Some(30), Self::Year => Some(365), Self::Range => None }
    }
}

const PRESETS: [(Span, &str); 5] = [(Span::Day,"range.day"), (Span::Week,"range.week"), (Span::Month,"range.month"), (Span::Year,"range.year"), (Span::Range,"energy.span_range")];

#[component]
pub fn DateField(
    label: Signal<String>,
    day: Signal<i64>,
    on_change: Callback<i64>,
    #[prop(optional)] name: Option<&'static str>,
    #[prop(optional_no_strip)] min: Option<i64>,
    #[prop(optional_no_strip)] max: Option<i64>,
    #[prop(optional)] focus: bool,
) -> impl IntoView {
    view! {
        <label>{move || label.get()}
            <input type="date" name=name data-popover-focus=focus.then_some("")
                prop:value=move || zurich::format_date(day.get()) min=min.map(zurich::format_date) max=max.map(zurich::format_date)
                on:change=move |event| {
                    if let Some(selected) = zurich::parse_date(&event_target_value(&event)) { on_change.run(selected); }
                } />
        </label>
    }
}

pub fn period_control(
    selected: impl Into<Signal<Span>>,
    select: impl Fn(Span) + Copy + Send + Sync + 'static,
    end_day: impl Fn() -> i64 + Copy + Send + Sync + 'static,
    shift: impl Fn(i64) + Copy + Send + Sync + 'static,
    today: impl Fn() + Copy + Send + Sync + 'static,
    choose_end: impl Fn(i64) + Copy + Send + Sync + 'static,
    at_latest: impl Fn() -> bool + Copy + Send + Sync + 'static,
    custom: impl Into<Signal<(i64, i64)>>,
    choose_custom: impl Fn(i64, i64) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let selected = selected.into();
    let custom = custom.into();
    let date_button = NodeRef::<leptos::html::Button>::new();
    let date_open = RwSignal::new(false);
    let close_date = Callback::new(move |_: ()| date_open.set(false));
    view! {
        <fieldset class="range period-control" aria-label=move || t("range.title")>
            <div class="period-navigation">
                <button type="button" aria-label=move || t("energy.previous") title=move || t("energy.previous") on:click=move |_| shift(-1)>"‹"</button>
                <button type="button" class="period-date" node_ref=date_button
                    aria-expanded=move || date_open.get().to_string()
                    on:click=move |_| date_open.update(|open| *open = !*open)>
                    <time datetime=move || zurich::format_date(end_day())>{move || date_text(end_day())}</time>
                </button>
                <crate::popover::Popover anchor=date_button open=date_open.into() on_dismiss=close_date
                    label=Signal::derive(|| t("energy.date")) closable=Signal::derive(|| true) top_layer=true>
                    <div class="period-picker">
                        <DateField label=Signal::derive(|| t("energy.date")) day=Signal::derive(end_day)
                            focus=true on_change=Callback::new(choose_end) />
                        <button type="button" on:click=move |_| { today(); date_open.set(false); }>
                            {move || t("range.today")}
                        </button>
                    </div>
                </crate::popover::Popover>
                <button type="button" aria-label=move || t("energy.next") title=move || t("energy.next") disabled=at_latest on:click=move |_| shift(1)>"›"</button>
            </div>
            <div class="period-presets">
                {PRESETS.iter().map(|&(value, key)| view! {
                    <button type="button" aria-pressed=move || (selected.get() == value).to_string()
                        on:click=move |_| if selected.get_untracked() != value { select(value) }>{move || t(key)}</button>
                }).collect_view()}
            </div>
            {move || (selected.get() == Span::Range).then(|| view! {
                <div class="period-custom">
                    <DateField label=Signal::derive(|| t("energy.from")) name="from" day=Signal::derive(move || custom.get().0)
                        on_change=Callback::new(move |from| choose_custom(from, custom.get_untracked().1.max(from))) />
                    <DateField label=Signal::derive(|| t("energy.to")) name="to" day=Signal::derive(move || custom.get().1)
                        on_change=Callback::new(move |to| choose_custom(custom.get_untracked().0.min(to), to)) />
                </div>
            })}
        </fieldset>
    }
}

/// Date limits for navigating a history view.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HistoryBounds {
    /// Clamp selected calendar dates to the epoch and today.
    Recorded,
    /// Presets end by today. Custom ranges may extend beyond the recorded dates.
    UnboundedCustomRange,
}

/// The selected period and the live boundary captured when navigating away from now.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct HistoryPeriod {
    span: Span,
    custom: (i64, i64),
    past: Option<(i64, i64)>,
    bounds: HistoryBounds,
}

enum HistoryChange {
    Select(Span),
    Shift(i64),
    Today,
    ChooseEnd(i64),
    ChooseCustom(i64, i64),
}

impl HistoryPeriod {
    pub fn new(today: i64, bounds: HistoryBounds) -> Self {
        Self { span: Span::Day, custom: (today - 6, today), past: None, bounds }
    }

    pub fn interval(self, now: i64) -> (i64, i64) {
        history_interval(self.span, self.custom, self.past.map(|(end, _)| end), now)
    }

    pub fn duration(self) -> i64 {
        self.span.days().map_or_else(|| {
            let (start, end) = self.interval(0);
            end - start
        }, |days| days * zurich::DAY)
    }

    pub fn is_rolling(self) -> bool {
        self.span != Span::Range && self.past.is_none()
    }

    fn end_day(self, today: i64) -> i64 {
        if self.span == Span::Range { self.custom.1 }
        else { self.past.map_or(today, |(end, _)| zurich::local_day(end)) }
    }

    fn at_latest(self, today: i64) -> bool {
        self.is_rolling() || self.span == Span::Range && self.bounds == HistoryBounds::Recorded && self.custom.1 == today
    }

    fn apply(&mut self, change: HistoryChange, today: i64, now: i64) {
        match change {
            HistoryChange::Select(span) => {
                if self.span == Span::Range && span != Span::Range {
                    self.select_preset_end(self.custom.1, today, now);
                }
                self.span = span;
            }
            HistoryChange::Shift(direction) => self.shift(direction, today, now),
            HistoryChange::Today => self.choose_end(today, today, now),
            HistoryChange::ChooseEnd(day) => self.choose_end(day, today, now),
            HistoryChange::ChooseCustom(from, to) => self.set_custom(from, to, today),
        }
    }

    fn select_preset_end(&mut self, day: i64, today: i64, now: i64) {
        self.past = (day < today).then(|| (zurich::midnight(day + 1) - 1, now));
    }

    fn choose_end(&mut self, day: i64, today: i64, now: i64) {
        let day = match self.bounds {
            HistoryBounds::Recorded => day.clamp(0, today),
            HistoryBounds::UnboundedCustomRange => day.min(today),
        };
        if self.span == Span::Range {
            let (from, to) = self.custom;
            self.set_custom(day - (to - from), day, today);
        } else {
            self.select_preset_end(day, today, now);
        }
    }

    fn shift(&mut self, direction: i64, today: i64, now: i64) {
        if let Some(days) = self.span.days() {
            let (end, live) = self.past.unwrap_or((now, now));
            let next = shift_preset_end(end, direction, days);
            let end = match self.bounds {
                HistoryBounds::Recorded => next.max(0),
                HistoryBounds::UnboundedCustomRange => next,
            };
            self.past = (next < live).then_some((end, live));
        } else {
            let (from, to) = self.custom;
            let duration = to - from;
            let next = to + direction * (duration + 1);
            let end = match self.bounds {
                HistoryBounds::Recorded => next.clamp(duration, today),
                HistoryBounds::UnboundedCustomRange => next,
            };
            self.set_custom(end - duration, end, today);
        }
    }

    fn set_custom(&mut self, from: i64, to: i64, today: i64) {
        self.custom = match self.bounds {
            HistoryBounds::Recorded => (from.clamp(0, today), to.clamp(0, today)),
            HistoryBounds::UnboundedCustomRange => (from, to),
        };
    }
}

/// Connect history navigation to the common period widget. Refreshing today is left to the view.
pub fn history_period_control(
    period: RwSignal<HistoryPeriod>,
    today: Signal<i64>,
    now: impl Fn() -> i64 + Copy + Send + Sync + 'static,
    on_change: impl Fn(HistoryPeriod, HistoryPeriod) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let apply = move |change| {
        let previous = period.get_untracked();
        let mut next = previous;
        next.apply(change, today.get_untracked(), now());
        period.set(next);
        on_change(previous, next);
    };
    period_control(
        Signal::derive(move || period.get().span),
        move |span| apply(HistoryChange::Select(span)),
        move || period.get().end_day(today.get()),
        move |direction| apply(HistoryChange::Shift(direction)),
        move || apply(HistoryChange::Today),
        move |day| apply(HistoryChange::ChooseEnd(day)),
        move || period.get().at_latest(today.get()),
        Signal::derive(move || period.get().custom),
        move |from, to| apply(HistoryChange::ChooseCustom(from, to)),
    )
}

/// Format a civil date using the selected interface language.
pub fn date_text(days: i64) -> String {
    let (y, m, d) = zurich::civil_from_days(days);
    match language().as_str() {
        "de" | "fr" => format!("{d:02}.{m:02}.{y}"),
        _ => format!("{d:02}/{m:02}/{y}"),
    }
}

/// Shift a preset by whole civil days when it ends at midnight, and by elapsed days when it rolls.
pub fn shift_preset_end(end: i64, direction: i64, days: i64) -> i64 {
    let day = zurich::local_day(end);
    let shift = direction * days;
    if end + 1 == zurich::midnight(day + 1) {
        zurich::midnight(day + 1 + shift) - 1
    } else {
        end + shift * zurich::DAY
    }
}

/// Half-open history bounds. Date selections follow Zurich civil days, while
/// rolling presets end immediately after the selected or current second.
pub fn history_interval(span: Span, custom: (i64, i64), past: Option<i64>, now: i64) -> (i64, i64) {
    let Some(days) = span.days() else {
        return (zurich::midnight(custom.0), zurich::midnight(custom.1 + 1));
    };
    let cutoff = past.unwrap_or(now);
    let end = cutoff + 1;
    let last = zurich::local_day(cutoff);
    let start = if past.is_some() && end == zurich::midnight(last + 1) {
        zurich::midnight(last + 1 - days)
    } else {
        end - days * zurich::DAY
    };
    (start, end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_calendar_dates_include_the_whole_zurich_day_and_exclude_the_next_midnight() {
        for (date, duration) in [("2026-03-29", 23 * 3600), ("2026-10-25", 25 * 3600)] {
            let day = zurich::parse_date(date).unwrap();
            let start = zurich::midnight(day);
            let end = start + duration;
            assert_eq!(history_interval(Span::Range, (day, day), None, end + 900), (start, end));
            assert_eq!(history_interval(Span::Day, (0, 0), Some(end - 1), end + 900), (start, end));
            assert_eq!(history_interval(Span::Week, (0, 0), Some(end - 1), end + 900), (zurich::midnight(day - 6), end));
        }
        assert_eq!(history_interval(Span::Day, (0, 0), None, 1_000_000), (1_000_001 - zurich::DAY, 1_000_001));
    }

    #[test]
    fn the_original_live_boundary_restores_the_rolling_preset_after_time_has_passed() {
        let today = zurich::parse_date("2026-12-20").unwrap();
        let now = zurich::midnight(today) + 12 * 3600;
        let later = now + 300;
        let week = 7 * zurich::DAY;
        for bounds in [HistoryBounds::Recorded, HistoryBounds::UnboundedCustomRange] {
            let mut period = HistoryPeriod::new(today, bounds);
            period.apply(HistoryChange::Select(Span::Week), today, now);
            period.apply(HistoryChange::Shift(-1), today, now);
            assert_eq!(period.interval(later), (now + 1 - 2 * week, now + 1 - week));
            period.apply(HistoryChange::Shift(1), today, later);
            assert!(period.is_rolling());
            assert_eq!(period.interval(later), (later + 1 - week, later + 1));
        }
    }

    #[test]
    fn shifting_a_custom_range_keeps_its_width_at_the_chosen_date_limit() {
        let today = zurich::parse_date("2026-12-20").unwrap();
        let now = zurich::midnight(today) + 12 * 3600;
        for (bounds, end, latest) in [
            (HistoryBounds::Recorded, today, true),
            (HistoryBounds::UnboundedCustomRange, today + 5, false),
        ] {
            let mut period = HistoryPeriod::new(today, bounds);
            period.apply(HistoryChange::Select(Span::Range), today, now);
            period.apply(HistoryChange::ChooseCustom(today - 8, today - 2), today, now);
            period.apply(HistoryChange::Shift(1), today, now);
            assert_eq!(period.custom, (end - 6, end));
            assert_eq!(period.at_latest(today), latest);
            assert_eq!(period.interval(now), (zurich::midnight(end - 6), zurich::midnight(end + 1)));
        }
    }

    #[test]
    fn switching_from_a_custom_range_to_a_preset_keeps_its_past_end_date() {
        let today = zurich::parse_date("2026-12-20").unwrap();
        let now = zurich::midnight(today) + 12 * 3600;
        let last = today - 3;
        let mut period = HistoryPeriod::new(today, HistoryBounds::Recorded);
        period.apply(HistoryChange::Select(Span::Range), today, now);
        period.apply(HistoryChange::ChooseEnd(last), today, now);
        assert_eq!(period.custom, (last - 6, last));
        period.apply(HistoryChange::Select(Span::Month), today, now);
        assert_eq!(period.end_day(today), last);
        assert_eq!(period.interval(now), (zurich::midnight(last - 29), zurich::midnight(last + 1)));
        period.apply(HistoryChange::Today, today, now);
        assert!(period.is_rolling());
    }
}
