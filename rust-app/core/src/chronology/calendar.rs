use std::{fmt, str::FromStr};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub const TICK_LIMIT: i128 = 10_i128.pow(30);
pub const YEAR_LIMIT: i64 = 1_000_000_000_000;

/// A signed coordinate or duration. An axis supplies the meaning of one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tick(i128);

impl Tick {
    pub fn new(value: i128) -> Result<Self, String> {
        (-TICK_LIMIT..=TICK_LIMIT)
            .contains(&value)
            .then_some(Self(value))
            .ok_or_else(|| "Tick is outside the supported range.".into())
    }

    pub const fn get(self) -> i128 {
        self.0
    }
}

impl fmt::Display for Tick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for Tick {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        Self::new(
            text.parse()
                .map_err(|_| "Expected a signed decimal tick.")?,
        )
    }
}

impl Serialize for Tick {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Tick {
    fn deserialize<D: Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
        let text = String::deserialize(decoder)?;
        let tick: Self = text.parse().map_err(serde::de::Error::custom)?;
        if tick.to_string() != text {
            return Err(serde::de::Error::custom(
                "Use canonical decimal tick strings.",
            ));
        }
        Ok(tick)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Moment {
    pub axis: String,
    pub tick: Tick,
}

impl Moment {
    pub fn elapsed_since(&self, other: &Self) -> Result<i128, String> {
        if self.axis != other.axis {
            return Err("These dates have no defined temporal relationship.".into());
        }
        Ok(self.tick.get() - other.tick.get())
    }

    pub fn add_ticks(&self, duration: i128) -> Result<Self, String> {
        Ok(Self {
            axis: self.axis.clone(),
            tick: Tick::new(
                self.tick
                    .get()
                    .checked_add(duration)
                    .ok_or("Duration overflow.")?,
            )?,
        })
    }

    pub fn subtract_ticks(&self, duration: i128) -> Result<Self, String> {
        self.add_ticks(duration.checked_neg().ok_or("Duration overflow.")?)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calendar {
    pub id: String,
    pub name: String,
    pub axis: String,
    pub year_zero: bool,
    #[serde(default)]
    pub eras: Vec<Era>,
    pub rules: Vec<Rule>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Era {
    pub id: String,
    pub name: String,
    pub anchor_year: i64,
    pub first_label: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year_zero: Option<bool>,
    #[serde(default)]
    pub descending: bool,
    pub years: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub id: String,
    pub anchor: Tick,
    /// Internal year uses astronomical numbering, even if labels skip zero.
    pub anchor_year: i64,
    pub anchor_day: u32,
    pub ticks_per_day: u64,
    #[serde(default)]
    pub clock: Vec<Subdivision>,
    #[serde(default)]
    pub weekdays: Vec<String>,
    #[serde(default)]
    pub anchor_weekday: u32,
    pub patterns: Vec<Vec<Segment>>,
    /// Pattern indices repeated with Euclidean indexing around internal year zero.
    pub cycle: Vec<u16>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub overrides: Vec<YearOverride>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct YearOverride {
    pub year: i64,
    pub pattern: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Subdivision {
    pub name: String,
    pub radix: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SegmentKind {
    Month,
    Days,
    Intercalary,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Segment {
    pub name: String,
    pub kind: SegmentKind,
    pub days: u32,
    pub advances_week: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CivilDate {
    pub rule: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub era: Option<String>,
    pub year: i64,
    /// One-based ordinal, including intercalary days.
    pub day: u32,
    #[serde(default)]
    pub time: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateParts {
    pub segment: String,
    pub kind: SegmentKind,
    pub day_in_segment: u32,
    pub weekday: Option<String>,
    pub clock: Vec<u32>,
    pub remaining_ticks: u64,
}

struct PreparedRule<'a> {
    rule: &'a Rule,
    days: Vec<i128>,
    week: Vec<i128>,
    adjustments: Vec<(i64, i128, i128)>,
    anchor_day: i128,
    anchor_week: i128,
}

impl<'a> PreparedRule<'a> {
    fn prepare(rule: &'a Rule) -> Result<Self, String> {
        let valid = |s: &str| !s.trim().is_empty() && s.len() <= 160;
        if !crate::valid_id(&rule.id)
            || !(-YEAR_LIMIT..=YEAR_LIMIT).contains(&rule.anchor_year)
            || !(1..=1_000_000_000_000).contains(&rule.ticks_per_day)
            || !(1..=128).contains(&rule.patterns.len())
            || !(1..=4096).contains(&rule.cycle.len())
            || rule.overrides.len() > 4096
            || rule.weekdays.len() > 128
            || rule.weekdays.iter().any(|s| !valid(s))
            || rule.anchor_weekday as usize >= rule.weekdays.len().max(1)
            || rule.clock.len() > 12
        {
            return Err(format!("Invalid calendar rule {}.", rule.id));
        }
        let mut unit = rule.ticks_per_day;
        for subdivision in &rule.clock {
            let radix = u64::from(subdivision.radix);
            if radix < 2 || !unit.is_multiple_of(radix) || !valid(&subdivision.name) {
                return Err("Clock subdivisions must divide the preceding unit exactly.".into());
            }
            unit /= radix;
        }
        let mut totals = Vec::with_capacity(rule.patterns.len());
        for pattern in &rule.patterns {
            let mut names = std::collections::BTreeSet::new();
            if !(1..=128).contains(&pattern.len())
                || pattern.iter().any(|s| {
                    !valid(&s.name) || !names.insert(&s.name) || !(1..=1_000_000).contains(&s.days)
                })
            {
                return Err(
                    "A year pattern requires named segments of 1 to 1,000,000 days.".into(),
                );
            }
            let days = pattern.iter().map(|s| i128::from(s.days)).sum::<i128>();
            let week = pattern
                .iter()
                .filter(|s| s.advances_week)
                .map(|s| i128::from(s.days))
                .sum::<i128>();
            totals.push((days, week));
        }
        let mut prepared = Self {
            rule,
            days: vec![0],
            week: vec![0],
            adjustments: Vec::with_capacity(rule.overrides.len()),
            anchor_day: 0,
            anchor_week: 0,
        };
        for &index in &rule.cycle {
            let &(days, week) = totals
                .get(usize::from(index))
                .ok_or("Cycle references a missing year pattern.")?;
            prepared.days.push(prepared.days.last().unwrap() + days);
            prepared.week.push(prepared.week.last().unwrap() + week);
        }
        let mut previous = None;
        let (mut day_delta, mut week_delta) = (0, 0);
        for change in &rule.overrides {
            if previous.is_some_and(|year| year >= change.year)
                || !(-YEAR_LIMIT..=YEAR_LIMIT).contains(&change.year)
            {
                return Err(
                    "Year overrides must be sorted and use distinct supported years.".into(),
                );
            }
            let new = totals
                .get(usize::from(change.pattern))
                .ok_or("Year override references a missing pattern.")?;
            let old = totals[prepared.repeating_pattern(change.year)];
            day_delta += new.0 - old.0;
            week_delta += new.1 - old.1;
            prepared
                .adjustments
                .push((change.year, day_delta, week_delta));
            previous = Some(change.year);
        }
        prepared.anchor_day = prepared.absolute_day(rule.anchor_year, rule.anchor_day)?;
        prepared.anchor_week = prepared.week_count(rule.anchor_year, rule.anchor_day)?;
        Ok(prepared)
    }

    fn prefix(&self, year: i64, weekdays: bool) -> i128 {
        let table = if weekdays { &self.week } else { &self.days };
        let cycle = self.rule.cycle.len() as i64;
        let changes = |at| {
            let index = self.adjustments.partition_point(|change| change.0 < at);
            self.adjustments[..index]
                .last()
                .map_or(0, |c| if weekdays { c.2 } else { c.1 })
        };
        i128::from(year.div_euclid(cycle)) * table[cycle as usize]
            + table[year.rem_euclid(cycle) as usize]
            + changes(year)
            - changes(0)
    }

    fn repeating_pattern(&self, year: i64) -> usize {
        let index = year.rem_euclid(self.rule.cycle.len() as i64) as usize;
        usize::from(self.rule.cycle[index])
    }

    fn pattern(&self, year: i64) -> &[Segment] {
        let index = self
            .rule
            .overrides
            .binary_search_by_key(&year, |entry| entry.year)
            .map_or_else(
                |_| self.repeating_pattern(year),
                |index| usize::from(self.rule.overrides[index].pattern),
            );
        &self.rule.patterns[index]
    }

    fn segment(&self, year: i64, day: u32) -> Result<(&Segment, u32, i128), String> {
        let mut offset = day.checked_sub(1).ok_or("Days are one-based.")?;
        let mut week = 0;
        for segment in self.pattern(year) {
            if offset < segment.days {
                return Ok((
                    segment,
                    offset + 1,
                    week + if segment.advances_week {
                        i128::from(offset)
                    } else {
                        0
                    },
                ));
            }
            offset -= segment.days;
            if segment.advances_week {
                week += i128::from(segment.days);
            }
        }
        Err("Day is outside the selected year's pattern.".into())
    }

    fn week_count(&self, year: i64, day: u32) -> Result<i128, String> {
        Ok(self.prefix(year, true) + self.segment(year, day)?.2)
    }

    fn absolute_day(&self, year: i64, day: u32) -> Result<i128, String> {
        self.segment(year, day)?;
        Ok(self.prefix(year, false) + i128::from(day - 1))
    }

    fn year_length(&self, year: i64) -> u32 {
        self.pattern(year).iter().map(|s| s.days).sum()
    }

    fn to_tick(&self, year: i64, day: u32, time: u64) -> Result<Tick, String> {
        if time >= self.rule.ticks_per_day {
            return Err("Time is outside the day.".into());
        }
        Tick::new(
            self.rule.anchor.get()
                + (self.absolute_day(year, day)? - self.anchor_day)
                    * i128::from(self.rule.ticks_per_day)
                + i128::from(time),
        )
    }

    fn at(&self, tick: Tick) -> Result<(i64, u32, u64), String> {
        let offset = tick.get() - self.rule.anchor.get();
        let day_ticks = i128::from(self.rule.ticks_per_day);
        let day = self.anchor_day + offset.div_euclid(day_ticks);
        let (year, ordinal) = if self.adjustments.is_empty() {
            let cycle_days = *self.days.last().unwrap();
            let remainder = day.rem_euclid(cycle_days);
            let index = self.days.partition_point(|&start| start <= remainder) - 1;
            let year = day.div_euclid(cycle_days) * i128::from(self.rule.cycle.len() as u64)
                + index as i128;
            (year, remainder - self.days[index] + 1)
        } else {
            // A sparse exception changes the offset of every later year. Locate the
            // containing year by its monotone prefix instead of walking the exceptions.
            let (mut low, mut high) = (-YEAR_LIMIT, YEAR_LIMIT + 1);
            while high - low > 1 {
                let mid = low + (high - low) / 2;
                if self.prefix(mid, false) <= day {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            (i128::from(low), day - self.prefix(low, false) + 1)
        };
        if year.abs() > i128::from(YEAR_LIMIT)
            || ordinal < 1
            || ordinal > i128::from(self.year_length(year as i64))
        {
            return Err("Date is outside the supported year range.".into());
        }
        Ok((
            year as i64,
            ordinal as u32,
            offset.rem_euclid(day_ticks) as u64,
        ))
    }
}

/// Validated prefix tables, reusable by a request, timeline index or future adapter.
pub struct CalendarEngine<'a> {
    calendar: &'a Calendar,
    rules: Vec<PreparedRule<'a>>,
}

impl<'a> CalendarEngine<'a> {
    pub fn new(calendar: &'a Calendar) -> Result<Self, String> {
        if !crate::valid_id(&calendar.id)
            || !crate::valid_id(&calendar.axis)
            || calendar.name.trim().is_empty()
            || calendar.name.len() > 160
            || !(1..=128).contains(&calendar.rules.len())
            || calendar.eras.len() > 128
            || calendar
                .rules
                .windows(2)
                .any(|r| r[0].anchor >= r[1].anchor)
        {
            return Err("Calendar names, IDs or reform order are invalid.".into());
        }
        let mut rules = Vec::with_capacity(calendar.rules.len());
        let mut ids = std::collections::BTreeSet::new();
        for rule in &calendar.rules {
            if !ids.insert(&rule.id) {
                return Err("Duplicate calendar rule ID.".into());
            }
            rules.push(PreparedRule::prepare(rule)?);
        }
        ids.clear();
        for era in &calendar.eras {
            if !crate::valid_id(&era.id)
                || !ids.insert(&era.id)
                || era.name.trim().is_empty()
                || era.name.len() > 160
                || !(1..=YEAR_LIMIT as u64).contains(&era.years)
                || !(-YEAR_LIMIT..=YEAR_LIMIT).contains(&era.anchor_year)
                || era.first_label.abs_diff(0) > YEAR_LIMIT as u64
                || (era.anchor_year
                    + if era.descending {
                        -(era.years as i64 - 1)
                    } else {
                        era.years as i64 - 1
                    })
                .abs()
                    > YEAR_LIMIT
                || Self::label_to_internal(
                    era.first_label,
                    era.year_zero.unwrap_or(calendar.year_zero),
                )
                .and_then(|year| {
                    Self::internal_to_label(
                        year + era.years as i64 - 1,
                        era.year_zero.unwrap_or(calendar.year_zero),
                    )
                })
                .is_err()
            {
                return Err("Calendar era IDs, labels or year ranges are invalid.".into());
            }
        }
        Ok(Self { calendar, rules })
    }

    fn rule_at(&self, tick: Tick) -> &PreparedRule<'_> {
        &self.rules[self
            .rules
            .partition_point(|r| r.rule.anchor <= tick)
            .saturating_sub(1)]
    }

    fn label_to_internal(label: i64, year_zero: bool) -> Result<i64, String> {
        if !(-YEAR_LIMIT..=YEAR_LIMIT).contains(&label) {
            return Err("Year label is outside the supported range.".into());
        }
        match (year_zero, label) {
            (false, 0) => Err("This year numbering has no year zero.".into()),
            (false, y) if y > 0 => Ok(y - 1),
            _ => Ok(label),
        }
    }

    fn internal_to_label(year: i64, year_zero: bool) -> Result<i64, String> {
        let label = year + i64::from(!year_zero && year >= 0);
        if !(-YEAR_LIMIT..=YEAR_LIMIT).contains(&label) {
            return Err("Year label is outside the supported range.".into());
        }
        Ok(label)
    }

    fn internal_year(&self, date: &CivilDate) -> Result<i64, String> {
        if let Some(id) = &date.era {
            let era = self
                .calendar
                .eras
                .iter()
                .find(|era| &era.id == id)
                .ok_or("Unknown era.")?;
            let zero = era.year_zero.unwrap_or(self.calendar.year_zero);
            let offset = Self::label_to_internal(date.year, zero)?
                - Self::label_to_internal(era.first_label, zero)?;
            if !(0..era.years as i64).contains(&offset) {
                return Err("Year label is outside the named era.".into());
            }
            return Ok(era.anchor_year + if era.descending { -offset } else { offset });
        }
        Self::label_to_internal(date.year, self.calendar.year_zero)
    }

    pub fn to_moment(&self, date: &CivilDate) -> Result<Moment, String> {
        let rule = self
            .rules
            .iter()
            .find(|r| r.rule.id == date.rule)
            .ok_or("Unknown reform rule.")?;
        let tick = rule.to_tick(self.internal_year(date)?, date.day, date.time)?;
        if self.rule_at(tick).rule.id != date.rule {
            return Err("This civil date falls outside the selected reform rule.".into());
        }
        Ok(Moment {
            tick,
            axis: self.calendar.axis.clone(),
        })
    }

    pub fn civil_at(&self, moment: &Moment, era: Option<&str>) -> Result<CivilDate, String> {
        if moment.axis != self.calendar.axis {
            return Err("These calendars have no defined temporal relationship.".into());
        }
        let rule = self.rule_at(moment.tick);
        let (year, day, time) = rule.at(moment.tick)?;
        let year = if let Some(id) = era {
            let era = self
                .calendar
                .eras
                .iter()
                .find(|era| era.id == id)
                .ok_or("Unknown era.")?;
            let offset = if era.descending {
                era.anchor_year - year
            } else {
                year - era.anchor_year
            };
            if !(0..era.years as i64).contains(&offset) {
                return Err("Moment is outside the named era.".into());
            }
            let zero = era.year_zero.unwrap_or(self.calendar.year_zero);
            Self::internal_to_label(
                Self::label_to_internal(era.first_label, zero)? + offset,
                zero,
            )?
        } else {
            Self::internal_to_label(year, self.calendar.year_zero)?
        };
        Ok(CivilDate {
            rule: rule.rule.id.clone(),
            era: era.map(str::to_owned),
            year,
            day,
            time,
        })
    }

    pub fn date_in_segment(
        &self,
        rule: &str,
        era: Option<&str>,
        year: i64,
        name: &str,
        day: u32,
        time: u64,
    ) -> Result<CivilDate, String> {
        let mut date = CivilDate {
            rule: rule.into(),
            era: era.map(str::to_owned),
            year,
            day,
            time,
        };
        let prepared = self
            .rules
            .iter()
            .find(|r| r.rule.id == rule)
            .ok_or("Unknown reform rule.")?;
        let year = self.internal_year(&date)?;
        let mut ordinal = 0;
        for segment in prepared.pattern(year) {
            if segment.name == name {
                if !(1..=segment.days).contains(&day) {
                    return Err("Day is outside the named segment.".into());
                }
                date.day = ordinal + day;
                self.to_moment(&date)?;
                return Ok(date);
            }
            ordinal += segment.days;
        }
        Err("The selected year has no segment with that name.".into())
    }

    pub fn clock_ticks(&self, rule: &str, clock: &[u32], remainder: u64) -> Result<u64, String> {
        let rule = self
            .rules
            .iter()
            .find(|r| r.rule.id == rule)
            .ok_or("Unknown reform rule.")?
            .rule;
        if clock.len() != rule.clock.len() {
            return Err("Supply one clock value per subdivision.".into());
        }
        let mut ticks = 0;
        let mut unit = rule.ticks_per_day;
        for (&value, subdivision) in clock.iter().zip(&rule.clock) {
            if value >= subdivision.radix {
                return Err("Clock value is outside its subdivision.".into());
            }
            unit /= u64::from(subdivision.radix);
            ticks += u64::from(value) * unit;
        }
        if remainder >= unit {
            return Err("Additional ticks are outside the smallest clock subdivision.".into());
        }
        Ok(ticks + remainder)
    }

    pub fn date_parts(&self, date: &CivilDate) -> Result<DateParts, String> {
        let moment = self.to_moment(date)?;
        let rule = self.rule_at(moment.tick);
        let year = self.internal_year(date)?;
        let (segment, day_in_segment, week) = rule.segment(year, date.day)?;
        let names = &rule.rule.weekdays;
        let weekday = if segment.advances_week && !names.is_empty() {
            let offset = rule.prefix(year, true) + week - rule.anchor_week;
            Some(
                names[(i128::from(rule.rule.anchor_weekday) + offset)
                    .rem_euclid(names.len() as i128) as usize]
                    .clone(),
            )
        } else {
            None
        };
        let mut unit = rule.rule.ticks_per_day;
        let mut remainder = date.time;
        let mut clock = Vec::new();
        for subdiv in &rule.rule.clock {
            unit /= u64::from(subdiv.radix);
            clock.push((remainder / unit) as u32);
            remainder %= unit;
        }
        Ok(DateParts {
            segment: segment.name.clone(),
            kind: segment.kind.clone(),
            day_in_segment,
            weekday,
            clock,
            remaining_ticks: remainder,
        })
    }

    /// Counts anniversaries within one continuous rule. A short year uses its
    /// final day for anniversaries beyond its length.
    pub fn completed_years(&self, birth: &Moment, at: &Moment) -> Result<i64, String> {
        if at.elapsed_since(birth)? < 0 {
            return Err("The age date precedes the birth date.".into());
        }
        if birth.axis != self.calendar.axis {
            return Err("These calendars have no defined temporal relationship.".into());
        }
        let rule = self.rule_at(birth.tick);
        if rule.rule.id != self.rule_at(at.tick).rule.id {
            return Err("Choose an anniversary convention across this reform. Elapsed ticks remain available.".into());
        }
        // An era may name an internal year outside the default label range.
        let (by, born_day, born_time) = rule.at(birth.tick)?;
        let (ny, now_day, now_time) = rule.at(at.tick)?;
        let day = born_day.min(rule.year_length(ny));
        Ok(ny - by - i64::from((now_day, now_time) < (day, born_time)))
    }
}
