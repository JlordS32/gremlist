use chrono::{
    DateTime, Datelike, Days, Local, Months, NaiveDate, NaiveTime, TimeZone, Timelike, Weekday,
};
use serde::{Deserialize, Serialize};

const MORNING: u16 = 9 * 60;
const EVENING: u16 = 20 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Due {
    pub day: i32,
    pub minute: Option<u16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Repeat {
    Day,
    Workday,
    Week(u8),
    Month(u8),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub due: Option<Due>,
    pub repeat: Option<Repeat>,
    pub urgent: u8,
}

impl Plan {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

pub fn number(date: NaiveDate) -> i32 {
    date.num_days_from_ce()
}

pub fn date(day: i32) -> NaiveDate {
    NaiveDate::from_num_days_from_ce_opt(day).unwrap_or_default()
}

pub fn local(stamp: i64) -> DateTime<Local> {
    DateTime::from_timestamp_millis(stamp)
        .unwrap_or_default()
        .with_timezone(&Local)
}

pub fn day_of(stamp: i64) -> i32 {
    number(local(stamp).date_naive())
}

impl Due {
    pub fn rings_at(self) -> i64 {
        let minute = u32::from(self.minute.unwrap_or(MORNING)).min(1439);
        let time = NaiveTime::from_hms_opt(minute / 60, minute % 60, 0).unwrap_or_default();
        let wanted = date(self.day).and_time(time);
        (0..4)
            .find_map(|hours| {
                Local
                    .from_local_datetime(&(wanted + chrono::Duration::hours(hours)))
                    .earliest()
            })
            .map_or(i64::MAX, |at| at.timestamp_millis())
    }

    pub fn is_late(self, now: i64) -> bool {
        match self.minute {
            Some(_) => self.rings_at() < now,
            None => self.day < day_of(now),
        }
    }

    pub fn say(self, today: i32) -> String {
        let that = date(self.day);
        let day = match self.day - today {
            0 => "Today".to_owned(),
            1 => "Tomorrow".to_owned(),
            -1 => "Yesterday".to_owned(),
            2..=6 => that.format("%A").to_string(),
            _ if that.year() == date(today).year() => that.format("%a %-d %b").to_string(),
            _ => that.format("%-d %b %Y").to_string(),
        };
        match self.minute {
            Some(minute) => format!("{day} {}", clock(minute)),
            None => day,
        }
    }
}

pub fn clock(minute: u16) -> String {
    let (hour, rest) = (minute / 60 % 24, minute % 60);
    let half = if hour < 12 { "am" } else { "pm" };
    let hour = if hour.is_multiple_of(12) {
        12
    } else {
        hour % 12
    };
    if rest == 0 {
        format!("{hour} {half}")
    } else {
        format!("{hour}:{rest:02} {half}")
    }
}

impl Repeat {
    pub fn say(self) -> String {
        match self {
            Self::Day => "every day".into(),
            Self::Workday => "every weekday".into(),
            Self::Week(day) => format!("every {}", weekday(day).to_full()),
            Self::Month(_) => "every month".into(),
        }
    }

    fn fits(self, that: NaiveDate) -> bool {
        match self {
            Self::Day => true,
            Self::Workday => that.weekday().num_days_from_monday() < 5,
            Self::Week(day) => that.weekday() == weekday(day),
            Self::Month(day) => that.day() == u32::from(day.max(1)).min(last_day(that)),
        }
    }

    pub fn first(self, from: i32) -> i32 {
        (from..from + 40)
            .find(|day| self.fits(date(*day)))
            .unwrap_or(from)
    }

    pub fn after(self, due: i32, today: i32) -> i32 {
        self.first(due.max(today) + 1)
    }
}

trait FullName {
    fn to_full(self) -> &'static str;
}

impl FullName for Weekday {
    fn to_full(self) -> &'static str {
        DAYS[self.num_days_from_monday() as usize]
    }
}

const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

fn weekday(day: u8) -> Weekday {
    Weekday::try_from(day % 7).unwrap_or(Weekday::Mon)
}

fn last_day(that: NaiveDate) -> u32 {
    that.with_day(1)
        .and_then(|first| first.checked_add_months(Months::new(1)))
        .and_then(|next| next.pred_opt())
        .map_or(28, |last| last.day())
}

#[derive(Clone, Copy, PartialEq)]
enum Base {
    On(NaiveDate),
    Weekday(u8, bool),
}

#[derive(Default)]
struct Heard {
    base: Option<Base>,
    minute: Option<u16>,
    soon: Option<i64>,
    repeat: Option<Every>,
    urgent: u8,
    evening: bool,
    shaky: bool,
    firm: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Every {
    Day,
    Workday,
    Week,
    On(u8),
    Month,
}

pub fn read(text: &str, now: DateTime<Local>) -> (usize, Plan) {
    let words: Vec<(usize, &str)> = text
        .split_whitespace()
        .map(|word| (word.as_ptr() as usize - text.as_ptr() as usize, word))
        .collect();
    let from = words.len().saturating_sub(9).max(1);
    for start in from..words.len() {
        let tail: Vec<String> = words[start..]
            .iter()
            .map(|(_, word)| word.trim_end_matches(',').to_lowercase())
            .collect();
        if let Some(plan) = hear(&tail, now).and_then(|heard| settle(&heard, now)) {
            let kept = text[..words[start].0].trim_end();
            return (kept.len(), plan);
        }
    }
    (text.trim_end().len(), Plan::default())
}

pub fn read_alone(text: &str, now: DateTime<Local>) -> Option<Plan> {
    let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return None;
    }
    let mut heard = hear(&words, now)?;
    heard.shaky = false;
    settle(&heard, now)
}

fn put<T>(slot: &mut Option<T>, value: T) -> Option<()> {
    if slot.is_some() {
        return None;
    }
    *slot = Some(value);
    Some(())
}

fn hear(words: &[String], now: DateTime<Local>) -> Option<Heard> {
    let mut heard = Heard::default();
    let mut rest: &[String] = words;
    let today = now.date_naive();
    while let Some(word) = rest.first() {
        let word = word.as_str();
        let next = rest.get(1).map(String::as_str);
        let mut used = 1;
        match word {
            "!" | "!!" | "!!!" => {
                if heard.urgent > 0 {
                    return None;
                }
                heard.urgent = word.len().min(2) as u8;
            }
            "today" => put(&mut heard.base, Base::On(today))?,
            "tonight" => {
                put(&mut heard.base, Base::On(today))?;
                heard.evening = true;
            }
            "tomorrow" | "tmr" => put(&mut heard.base, Base::On(today + Days::new(1)))?,
            "daily" => put(&mut heard.repeat, Every::Day)?,
            "weekly" => put(&mut heard.repeat, Every::Week)?,
            "monthly" => put(&mut heard.repeat, Every::Month)?,
            "every" => {
                let every = match next? {
                    "day" => Every::Day,
                    "weekday" | "workday" => Every::Workday,
                    "week" => Every::Week,
                    "month" => Every::Month,
                    "morning" => {
                        put(&mut heard.minute, MORNING)?;
                        Every::Day
                    }
                    other => Every::On(day_named(other)?.0),
                };
                put(&mut heard.repeat, every)?;
                used = 2;
            }
            "in" => {
                let (amount, unit, count) = amount(&rest[1..])?;
                match unit {
                    'm' => put(&mut heard.soon, amount * 60_000)?,
                    'h' => put(&mut heard.soon, amount * 3_600_000)?,
                    'd' => put(
                        &mut heard.base,
                        Base::On(today.checked_add_days(Days::new(amount as u64))?),
                    )?,
                    'w' => put(
                        &mut heard.base,
                        Base::On(today.checked_add_days(Days::new(amount as u64 * 7))?),
                    )?,
                    _ => put(
                        &mut heard.base,
                        Base::On(today.checked_add_months(Months::new(amount as u32))?),
                    )?,
                }
                used = 1 + count;
            }
            "at" => {
                let (minute, count) = time(&rest[1..], true)?;
                put(&mut heard.minute, minute)?;
                used = 1 + count;
            }
            "next" if matches!(next, Some("week" | "month")) => {
                let that = if next == Some("week") {
                    today + Days::new(7 - u64::from(today.weekday().num_days_from_monday()))
                } else {
                    today.with_day(1)?.checked_add_months(Months::new(1))?
                };
                put(&mut heard.base, Base::On(that))?;
                used = 2;
            }
            "on" | "by" => {
                if next?.starts_with('!') {
                    return None;
                }
                heard.firm = true;
            }
            "this" | "next" => {
                let (base, _, count) = day(&rest[1..], word == "next", today)?;
                put(&mut heard.base, base)?;
                used = 1 + count;
            }
            _ => {
                if let Some((minute, count)) = time(rest, false) {
                    put(&mut heard.minute, minute)?;
                    used = count;
                } else {
                    let (base, shaky, count) = day(rest, false, today)?;
                    put(&mut heard.base, base)?;
                    heard.shaky |= shaky;
                    used = count;
                }
            }
        }
        rest = &rest[used..];
    }
    Some(heard)
}

fn settle(heard: &Heard, now: DateTime<Local>) -> Option<Plan> {
    if heard.shaky && !heard.firm && heard.minute.is_none() && heard.repeat.is_none() {
        return None;
    }
    let mut plan = Plan {
        urgent: heard.urgent,
        ..Plan::default()
    };
    if let Some(wait) = heard.soon {
        if heard.base.is_some() || heard.minute.is_some() || heard.repeat.is_some() {
            return None;
        }
        let at = local(now.timestamp_millis() + wait);
        plan.due = Some(Due {
            day: number(at.date_naive()),
            minute: Some(minute_of(&at)),
        });
        return Some(plan);
    }
    let minute = heard.minute.or(heard.evening.then_some(EVENING));
    let today = number(now.date_naive());
    let passed = minute.is_some_and(|minute| minute <= minute_of(&now));
    let from = today + i32::from(passed);
    let day = match heard.base {
        Some(Base::On(that)) => Some(number(that)),
        Some(Base::Weekday(day, next)) => {
            let start = if next {
                today + 7 - i32::from(day_in_week(today))
            } else if minute.is_some() {
                from
            } else {
                today + 1
            };
            Some(Repeat::Week(day).first(start))
        }
        None => None,
    };
    if let Some(every) = heard.repeat {
        let anchor = day.unwrap_or(from);
        let repeat = match every {
            Every::Day => Repeat::Day,
            Every::Workday => Repeat::Workday,
            Every::On(day) => Repeat::Week(day),
            Every::Week => Repeat::Week(day_in_week(anchor)),
            Every::Month => Repeat::Month(date(anchor).day() as u8),
        };
        plan.repeat = Some(repeat);
        plan.due = Some(Due {
            day: repeat.first(anchor),
            minute,
        });
    } else if day.is_some() || minute.is_some() {
        plan.due = Some(Due {
            day: day.unwrap_or(from),
            minute,
        });
    }
    Some(plan)
}

pub fn day_in_week(day: i32) -> u8 {
    date(day).weekday().num_days_from_monday() as u8
}

pub fn day_in_month(day: i32) -> u8 {
    date(day).day() as u8
}

fn minute_of(at: &DateTime<Local>) -> u16 {
    (at.hour() * 60 + at.minute()) as u16
}

fn day_named(word: &str) -> Option<(u8, bool)> {
    let word = word.trim_end_matches('s');
    DAYS.iter().enumerate().find_map(|(i, name)| {
        let name = name.to_lowercase();
        let known = word == name
            || word == &name[..3]
            || matches!(
                (i, word),
                (1, "tue" | "tues") | (3, "thur" | "thurs") | (2, "wedne")
            );
        known.then_some((i as u8, matches!(word, "sat" | "sun")))
    })
}

fn month_named(word: &str) -> Option<u32> {
    let word = word.trim_end_matches('.');
    MONTHS
        .iter()
        .position(|name| word == *name || (word.len() >= 3 && word == &name[..3]) || word == "sept")
        .map(|i| if word == "sept" { 9 } else { i as u32 + 1 })
}

fn day_number(word: &str) -> Option<u32> {
    let plain = ["st", "nd", "rd", "th"]
        .iter()
        .find_map(|end| word.strip_suffix(end))
        .unwrap_or(word);
    plain.parse().ok().filter(|day| (1..=31).contains(day))
}

fn day(words: &[String], next: bool, today: NaiveDate) -> Option<(Base, bool, usize)> {
    let first = words.first()?;
    if let Some((day, shaky)) = day_named(first) {
        return Some((Base::Weekday(day, next), shaky && !next, 1));
    }
    if let Ok(that) = NaiveDate::parse_from_str(first, "%Y-%m-%d") {
        return Some((Base::On(that), false, 1));
    }
    let second = words.get(1)?;
    let (day, month) = match (day_number(first), month_named(second)) {
        (Some(day), Some(month)) => (day, month),
        _ => (day_number(second)?, month_named(first)?),
    };
    let given = words
        .get(2)
        .filter(|word| word.len() == 4)
        .and_then(|word| word.parse::<i32>().ok())
        .filter(|year| (2000..2200).contains(year));
    if let Some(year) = given {
        return Some((
            Base::On(NaiveDate::from_ymd_opt(year, month, day)?),
            false,
            3,
        ));
    }
    let that = (0..9)
        .filter_map(|years| NaiveDate::from_ymd_opt(today.year() + years, month, day))
        .find(|that| *that >= today)?;
    Some((Base::On(that), false, 2))
}

fn time(words: &[String], after_at: bool) -> Option<(u16, usize)> {
    let word = words.first()?.as_str();
    match word {
        "noon" | "midday" => return Some((720, 1)),
        "morning" if after_at => return None,
        _ => {}
    }
    let mut used = 1;
    let (digits, half) = if let Some(digits) = word.strip_suffix("am") {
        (digits, Some(false))
    } else if let Some(digits) = word.strip_suffix("pm") {
        (digits, Some(true))
    } else {
        let half = match words.get(1).map(String::as_str) {
            Some("am") => Some(false),
            Some("pm") => Some(true),
            _ => None,
        };
        used += usize::from(half.is_some());
        (word, half)
    };
    let (hour, minute) = match digits.split_once([':', '.']) {
        Some((hour, minute)) if minute.len() == 2 => {
            (hour.parse::<u16>().ok()?, minute.parse::<u16>().ok()?)
        }
        Some(_) => return None,
        None => (digits.parse::<u16>().ok()?, 0),
    };
    let bare = !digits.contains(':');
    if minute > 59 || (half.is_none() && bare && !after_at) {
        return None;
    }
    let hour = match half {
        Some(_) if !(1..=12).contains(&hour) => return None,
        Some(true) => hour % 12 + 12,
        Some(false) => hour % 12,
        None if bare && (1..=7).contains(&hour) => hour + 12,
        None => hour,
    };
    (hour < 24).then_some((hour * 60 + minute, used))
}

fn amount(words: &[String]) -> Option<(i64, char, usize)> {
    let first = words.first()?.as_str();
    let split = first
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(first.len());
    let (count, unit, used) = if split > 0 && split < first.len() {
        (first[..split].parse().ok()?, &first[split..], 1)
    } else {
        let count = match first {
            "a" | "an" | "one" => 1,
            "two" => 2,
            "three" => 3,
            other => other.parse().ok()?,
        };
        (count, words.get(1)?.as_str(), 2)
    };
    if !(1..=999).contains(&count) {
        return None;
    }
    let unit = match unit {
        "m" | "min" | "mins" | "minute" | "minutes" => 'm',
        "h" | "hr" | "hrs" | "hour" | "hours" => 'h',
        "d" | "day" | "days" => 'd',
        "w" | "week" | "weeks" => 'w',
        "month" | "months" => 'M',
        _ => return None,
    };
    Some((count, unit, used))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wednesday() -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, 23, 14, 30, 0).unwrap()
    }

    fn heard(text: &str) -> (String, Plan) {
        let (end, plan) = read(text, wednesday());
        (text[..end].to_owned(), plan)
    }

    fn due(text: &str) -> (String, String) {
        let (words, plan) = heard(text);
        let when = plan.due.map_or("none".into(), |d| {
            let day = date(d.day).format("%m-%d");
            d.minute.map_or(day.to_string(), |m| {
                format!("{day} {:02}:{:02}", m / 60, m % 60)
            })
        });
        (words, when)
    }

    #[test]
    fn plain_words_become_dates() {
        for (text, words, when) in [
            ("send invoice friday 3pm", "send invoice", "12-25 15:00"),
            ("send invoice 3pm friday", "send invoice", "12-25 15:00"),
            ("call mum at 5", "call mum", "12-23 17:00"),
            ("call mum 9:15", "call mum", "12-24 09:15"),
            ("call mum 3:30 pm", "call mum", "12-23 15:30"),
            ("water plants tomorrow", "water plants", "12-24"),
            ("movie tonight", "movie", "12-23 20:00"),
            ("report by next friday", "report", "01-01"),
            ("report wednesday", "report", "12-30"),
            ("stand up wednesday 4pm", "stand up", "12-23 16:00"),
            ("stand up wednesday 1pm", "stand up", "12-30 13:00"),
            ("picnic on sun", "picnic", "12-27"),
            ("essay by 5pm", "essay", "12-23 17:00"),
            ("tax 3 jan", "tax", "01-03"),
            ("tax january 3rd", "tax", "01-03"),
            ("tax 24 dec 2026 noon", "tax", "12-24 12:00"),
            ("tax 2027-01-05", "tax", "01-05"),
            ("stretch in 2 hours", "stretch", "12-23 16:30"),
            ("stretch in 45m", "stretch", "12-23 15:15"),
            ("rent in 3 days", "rent", "12-26"),
            ("brunch sat 11am", "brunch", "12-26 11:00"),
            ("plan next week", "plan", "12-28"),
        ] {
            assert_eq!(due(text), (words.to_owned(), when.to_owned()), "{text}");
        }
    }

    #[test]
    fn ordinary_words_are_left_alone() {
        for text in [
            "watch the sun",
            "go for a march",
            "ask if we may",
            "friday",
            "today",
            "buy 3",
            "meet at the office",
            "read chapter 12",
            "Happy birthday!",
            "friday drinks with Sam",
            "check in",
            "stand by",
            "fix 404",
            "",
            "   ",
        ] {
            assert_eq!(heard(text).1, Plan::default(), "{text}");
        }
    }

    #[test]
    fn repeats_and_urgency_are_heard_too() {
        let (words, plan) = heard("stand up every weekday 9am !!");
        assert_eq!(words, "stand up");
        assert_eq!((plan.repeat, plan.urgent), (Some(Repeat::Workday), 2));
        assert_eq!(date(plan.due.unwrap().day).day(), 24);
        assert_eq!(heard("bins every monday").1.repeat, Some(Repeat::Week(0)));
        assert_eq!(heard("rent every month").1.repeat, Some(Repeat::Month(23)));
        assert_eq!(heard("shout !").1.urgent, 1);
        assert_eq!(heard("stand by !").0, "stand by");
        assert_eq!(heard("gym friday monday").0, "gym friday");
    }

    #[test]
    fn the_next_round_lands_on_the_right_day() {
        let day = |y, m, d| number(NaiveDate::from_ymd_opt(y, m, d).unwrap());
        let today = day(2026, 12, 23);
        let next = |repeat: Repeat, due| repeat.after(due, today);
        assert_eq!(next(Repeat::Day, today), today + 1);
        assert_eq!(next(Repeat::Day, today - 5), today + 1);
        assert_eq!(next(Repeat::Workday, day(2026, 12, 25)), day(2026, 12, 28));
        assert_eq!(next(Repeat::Week(0), day(2026, 12, 21)), day(2026, 12, 28));
        assert_eq!(next(Repeat::Week(4), day(2026, 12, 25)), day(2027, 1, 1));
        assert_eq!(next(Repeat::Month(31), day(2027, 1, 31)), day(2027, 2, 28));
        assert_eq!(next(Repeat::Month(31), day(2027, 2, 28)), day(2027, 3, 31));
    }

    #[test]
    fn dates_read_like_a_person_says_them() {
        let today = number(wednesday().date_naive());
        let say = |ahead: i32, minute| {
            Due {
                day: today + ahead,
                minute,
            }
            .say(today)
        };
        assert_eq!(say(0, Some(900)), "Today 3 pm");
        assert_eq!(say(1, Some(5)), "Tomorrow 12:05 am");
        assert_eq!(say(2, None), "Friday");
        assert_eq!(say(-3, None), "Sun 20 Dec");
        assert_eq!(say(20, None), "12 Jan 2027");
    }
}
