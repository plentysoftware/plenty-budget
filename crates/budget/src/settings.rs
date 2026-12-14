//! Budget's own settings (handover §7.3, §7.4, §9.1, §9.3): 0.2.1's `plenty_budget` keys and defaults, read the
//! way 0.2.1 read them (anything out of range takes the default), the new Notifications keys, and which stay on this
//! phone. They ride to Plenty Connect through Plenty Core's settings copy as `budget-<personId>`.

use serde_json::{json, Value};

use crate::json::Obj;
use crate::ledger::{BOTH, TRACKING};
use crate::period::{Rules, DEFAULT_ANCHOR, FORTNIGHT, MONTH};

/// The settings file's name (0.2.1's shared preferences file).
pub const FILE: &str = "plenty_budget";
/// The keys kept on this phone only.
pub const PHONE_ONLY: [&str; 4] = ["welcomed", "tab", "bill_reminders", "remind_at"];
/// The reminder time to start with: 6:00 pm, in minutes after midnight.
pub const REMIND_AT: i64 = 18 * 60;

/// Budget's settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// `dollar`, `sheet` or `both`.
    pub tracking: String,
    /// `month` or `fortnight`.
    pub period: String,
    /// 1 to 28.
    pub start_day: i64,
    /// A day a fortnight started on, `yyyy-MM-dd`.
    pub anchor: String,
    /// Roll over what is left.
    pub rollover: bool,
    /// Keep receipt photos.
    pub keep_photos: bool,
    /// First open is done (this phone).
    pub welcomed: bool,
    /// The tab it was left on (this phone).
    pub tab: String,
    /// Bill reminders (this phone).
    pub bill_reminders: bool,
    /// Remind at, minutes after midnight (this phone).
    pub remind_at: i64,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            tracking: BOTH.into(),
            period: MONTH.into(),
            start_day: 1,
            anchor: DEFAULT_ANCHOR.into(),
            rollover: true,
            keep_photos: true,
            welcomed: false,
            tab: String::new(),
            bill_reminders: true,
            remind_at: REMIND_AT,
        }
    }
}

fn s(o: &Obj, k: &str) -> Option<String> {
    o.get(k).and_then(Value::as_str).map(str::to_string)
}

fn b(o: &Obj, k: &str, d: bool) -> bool {
    match o.get(k) {
        Some(Value::Bool(x)) => *x,
        Some(Value::String(x)) if x.eq_ignore_ascii_case("true") => true,
        Some(Value::String(x)) if x.eq_ignore_ascii_case("false") => false,
        _ => d,
    }
}

fn i(o: &Obj, k: &str) -> Option<i64> {
    match o.get(k) {
        Some(Value::Number(n)) => n.as_i64(),
        Some(Value::String(x)) => x.trim().parse().ok(),
        _ => None,
    }
}

impl Settings {
    /// Read as 0.2.1's `BudgetPrefs` did: an unknown way of keeping track is Both, an unknown period Monthly, the
    /// start day held to 1 to 28, a bad anchor the default.
    pub fn read(o: &Obj) -> Settings {
        let d = Settings::default();
        Settings {
            tracking: s(o, "tracking")
                .filter(|t| TRACKING.contains(&t.as_str()))
                .unwrap_or(d.tracking),
            period: s(o, "period")
                .filter(|p| p == MONTH || p == FORTNIGHT)
                .unwrap_or(d.period),
            start_day: i(o, "start_day").unwrap_or(1).clamp(1, 28),
            anchor: s(o, "anchor")
                .filter(|a| crate::dates::parse(a).is_some())
                .unwrap_or(d.anchor),
            rollover: b(o, "rollover", true),
            keep_photos: b(o, "keep_photos", true),
            welcomed: b(o, "welcomed", false),
            tab: s(o, "tab").unwrap_or_default(),
            bill_reminders: b(o, "bill_reminders", true),
            remind_at: i(o, "remind_at")
                .filter(|m| (0..24 * 60).contains(m))
                .unwrap_or(REMIND_AT),
        }
    }

    /// As kept (and as the settings copy sends it, less the phone's own keys).
    pub fn json(&self) -> Obj {
        let v = json!({
            "tracking": self.tracking, "period": self.period, "start_day": self.start_day, "anchor": self.anchor,
            "rollover": self.rollover, "keep_photos": self.keep_photos, "welcomed": self.welcomed, "tab": self.tab,
            "bill_reminders": self.bill_reminders, "remind_at": self.remind_at,
        });
        v.as_object().cloned().unwrap_or_default()
    }

    /// The defaults, for Plenty Core's settings copy to register.
    pub fn defaults() -> Obj {
        let mut o = Settings::default().json();
        o.remove("tab");
        o
    }

    /// The period rules.
    pub fn rules(&self) -> Rules {
        Rules::from_settings(&self.period, self.start_day, &self.anchor)
    }

    /// "6:00 pm" or "18:00".
    pub fn remind_at_words(&self, hours24: bool) -> String {
        let (h, m) = (self.remind_at / 60, self.remind_at % 60);
        if hours24 {
            format!("{h:02}:{m:02}")
        } else {
            let h12 = if h % 12 == 0 { 12 } else { h % 12 };
            format!("{h12}:{m:02} {}", if h < 12 { "am" } else { "pm" })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_as_0_2_1_read_them() {
        let o = json!({"tracking": "sometimes", "period": "fortnight", "start_day": 31, "anchor": "nope", "rollover": false, "welcomed": true, "tab": "insights"});
        let s = Settings::read(o.as_object().unwrap());
        assert_eq!(s.tracking, "both");
        assert_eq!(s.period, "fortnight");
        assert_eq!(s.start_day, 28);
        assert_eq!(s.anchor, "2026-01-01");
        assert!(!s.rollover && s.keep_photos && s.welcomed);
        assert_eq!(s.tab, "insights");
        assert!(s.bill_reminders);
        assert_eq!(s.remind_at_words(false), "6:00 pm");
        assert_eq!(s.remind_at_words(true), "18:00");
        assert!(s.rules().fortnight);
        assert_eq!(Settings::read(&s.json()), s);
        assert!(!Settings::defaults().contains_key("tab"));
    }
}
