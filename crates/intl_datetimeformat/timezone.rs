pub use crate::timezone_future::TimeZoneOffset;
use crate::timezone_future::{FutureRule, year_from_seconds};
use crate::{Error, civil::CivilDateTime};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    sync::{
        Arc, OnceLock, RwLock,
        atomic::{AtomicU64, Ordering},
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OffsetInterval {
    pub start_sec: i64,
    pub end_sec: i64,
    pub offset: TimeZoneOffset,
}

impl OffsetInterval {
    #[inline]
    pub(crate) fn contains(&self, epoch_seconds: i64) -> bool {
        epoch_seconds >= self.start_sec && epoch_seconds < self.end_sec
    }
}

#[derive(Deserialize)]
struct PackedData {
    abbrvs: String,
    offsets: String,
    zones: Vec<String>,
    #[serde(default)]
    future: BTreeMap<String, FutureRule>,
}
#[derive(Clone, Copy)]
struct Transition {
    seconds: i64,
    offset: TimeZoneOffset,
}
struct Zone {
    name: String,
    transitions: Vec<Transition>,
    future: Option<FutureRule>,
}
#[cfg(feature = "compiled_data")]
mod compiled {
    use super::Transition;
    use crate::timezone_future::{FutureRule, Rule, TimeZoneOffset};
    use std::cmp::Ordering;
    use std::sync::OnceLock;

    const RAW_BLOB: &[u8] = include_bytes!(env!("FORMATJS_COMPILED_TIMEZONES"));
    const HEADER_LEN: usize = 16;
    const FUTURE_RECORD_LEN: usize = 24;
    const ZONE_RECORD_LEN: usize = 8;
    const NO_FUTURE: u16 = 0xFFFF;

    #[inline]
    fn blob() -> &'static [u8] {
        if RAW_BLOB.len() >= 8 && &RAW_BLOB[0..4] == b"FJZL" {
            static DECOMPRESSED: OnceLock<Box<[u8]>> = OnceLock::new();
            DECOMPRESSED.get_or_init(|| {
                let len = u32::from_le_bytes([RAW_BLOB[4], RAW_BLOB[5], RAW_BLOB[6], RAW_BLOB[7]])
                    as usize;
                formatjs_intl_data::decompress_lzma1_up_to(&RAW_BLOB[8..], len)
                    .expect("compiled_timezones LZMA1 decompress failed")
                    .into_boxed_slice()
            })
        } else {
            RAW_BLOB
        }
    }

    struct Layout {
        zone_count: usize,
        offset_base: usize,
        future_base: usize,
        zone_base: usize,
        names_base: usize,
        trans_offsets_base: usize,
        trans_data_base: usize,
        trans_table_count: usize,
    }

    #[inline]
    fn read_u16(offset: usize) -> u16 {
        let data = blob();
        u16::from_le_bytes([data[offset], data[offset + 1]])
    }

    #[inline]
    fn read_u32(offset: usize) -> u32 {
        let data = blob();
        u32::from_le_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ])
    }

    #[inline]
    fn read_i32(offset: usize) -> i32 {
        let data = blob();
        i32::from_le_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ])
    }

    fn layout() -> &'static Layout {
        static LAYOUT: OnceLock<Layout> = OnceLock::new();
        LAYOUT.get_or_init(|| {
            let data = blob();
            assert!(data.len() >= HEADER_LEN && &data[0..4] == b"FJTZ");
            let zone_count = read_u16(4) as usize;
            let offset_count = read_u16(6) as usize;
            let future_count = read_u16(8) as usize;
            let trans_table_count = read_u16(10) as usize;
            let names_len = read_u32(12) as usize;
            let offset_base = HEADER_LEN;
            let future_base = offset_base + offset_count * 4;
            let zone_base = future_base + future_count * FUTURE_RECORD_LEN;
            let names_base = zone_base + zone_count * ZONE_RECORD_LEN;
            let trans_offsets_base = names_base + names_len;
            let trans_data_base = trans_offsets_base + (trans_table_count + 1) * 4;
            Layout {
                zone_count,
                offset_base,
                future_base,
                zone_base,
                names_base,
                trans_offsets_base,
                trans_data_base,
                trans_table_count,
            }
        })
    }

    fn decode_uvarint(data: &[u8], cursor: &mut usize) -> u64 {
        let mut value = 0u64;
        let mut shift = 0u32;
        loop {
            let byte = data[*cursor];
            *cursor += 1;
            value |= u64::from(byte & 0x7F) << shift;
            if byte & 0x80 == 0 {
                return value;
            }
            shift += 7;
        }
    }

    fn decode_svarint(data: &[u8], cursor: &mut usize) -> i64 {
        let zz = decode_uvarint(data, cursor);
        ((zz >> 1) as i64) ^ (-((zz & 1) as i64))
    }

    #[inline]
    fn zone_record(layout: &Layout, index: usize) -> (usize, usize, usize, u16) {
        let off = layout.zone_base + index * ZONE_RECORD_LEN;
        let name_offset = read_u16(off) as usize;
        let name_len = blob()[off + 2] as usize;
        let trans_id = read_u16(off + 4) as usize;
        let future_id = read_u16(off + 6);
        (name_offset, name_len, trans_id, future_id)
    }

    #[inline]
    fn zone_name_by_index(layout: &Layout, index: usize) -> &'static str {
        let (name_offset, name_len, _, _) = zone_record(layout, index);
        let start = layout.names_base + name_offset;
        // SAFETY: generator writes validated ASCII timezone identifiers.
        unsafe { std::str::from_utf8_unchecked(&blob()[start..start + name_len]) }
    }

    #[inline]
    fn cmp_upper_ascii(name: &str, candidate: &str) -> Ordering {
        name.bytes()
            .map(|b| b.to_ascii_uppercase())
            .cmp(candidate.bytes().map(|b| b.to_ascii_uppercase()))
    }

    pub(super) fn index_of(key: &str) -> Option<usize> {
        let layout = layout();
        let mut lo = 0usize;
        let mut hi = layout.zone_count;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            match cmp_upper_ascii(zone_name_by_index(layout, mid), key) {
                Ordering::Less => lo = mid + 1,
                Ordering::Greater => hi = mid,
                Ordering::Equal => return Some(mid),
            }
        }
        None
    }

    pub(super) fn name(key: &str) -> Option<&'static str> {
        let layout = layout();
        Some(zone_name_by_index(layout, index_of(key)?))
    }

    #[inline]
    fn decode_offset(layout: &Layout, offset_id: usize) -> TimeZoneOffset {
        let packed = read_i32(layout.offset_base + offset_id * 4);
        TimeZoneOffset {
            seconds: packed >> 1,
            in_dst: (packed & 1) != 0,
        }
    }

    fn decode_rule(base: usize) -> Option<Rule> {
        let data = blob();
        let kind = data[base];
        if kind == 0 {
            return None;
        }
        let month = i64::from(data[base + 1]);
        let packed = read_u16(base + 2);
        let seconds = i64::from(read_i32(base + 4));
        match kind {
            1 => Some(Rule::Month {
                month,
                week: i64::from(packed >> 8),
                weekday: i64::from(packed & 0xFF),
                seconds,
            }),
            2 => Some(Rule::Day {
                day: i64::from(packed),
                seconds,
            }),
            3 => Some(Rule::Julian {
                day: i64::from(packed),
                seconds,
            }),
            _ => None,
        }
    }

    fn decode_future(layout: &Layout, future_id: u16) -> Option<FutureRule> {
        if future_id == NO_FUTURE {
            return None;
        }
        let base = layout.future_base + (future_id as usize) * FUTURE_RECORD_LEN;
        let standard_offset = read_i32(base);
        let raw_dst = read_i32(base + 4);
        let daylight_offset = (raw_dst != i32::MIN).then_some(raw_dst);
        let start = decode_rule(base + 8);
        let end = decode_rule(base + 16);
        Some(FutureRule::new(
            standard_offset,
            daylight_offset,
            start,
            end,
        ))
    }

    fn decode_transitions(layout: &Layout, trans_id: usize) -> &'static [Transition] {
        static CACHE: OnceLock<Box<[OnceLock<Box<[Transition]>>]>> = OnceLock::new();
        let slots = CACHE.get_or_init(|| {
            (0..layout.trans_table_count)
                .map(|_| OnceLock::new())
                .collect::<Vec<_>>()
                .into_boxed_slice()
        });
        slots[trans_id].get_or_init(|| {
            let start = read_u32(layout.trans_offsets_base + trans_id * 4) as usize;
            let end = read_u32(layout.trans_offsets_base + (trans_id + 1) * 4) as usize;
            let data = &blob()[layout.trans_data_base + start..layout.trans_data_base + end];
            let mut cursor = 0usize;
            let count = decode_uvarint(data, &mut cursor) as usize;
            let mut out = Vec::with_capacity(count);
            let mut prev: Option<i64> = None;
            for i in 0..count {
                let seconds = if i == 0 {
                    i64::MIN
                } else if let Some(prev_sec) = prev {
                    let enc = decode_uvarint(data, &mut cursor);
                    let delta = if enc & 1 == 0 {
                        (enc >> 1) * 60
                    } else {
                        enc >> 1
                    };
                    let sec = prev_sec + (delta as i64);
                    prev = Some(sec);
                    sec
                } else {
                    let sec = decode_svarint(data, &mut cursor);
                    prev = Some(sec);
                    sec
                };
                let offset_id = decode_uvarint(data, &mut cursor) as usize;
                out.push(Transition {
                    seconds,
                    offset: decode_offset(layout, offset_id),
                });
            }
            out.into_boxed_slice()
        })
    }

    #[derive(Clone, Copy)]
    struct CachedZone {
        transitions: &'static [Transition],
        future: Option<FutureRule>,
    }

    #[inline]
    pub(super) fn lookup_by_index(
        index: usize,
    ) -> Option<(&'static [Transition], Option<FutureRule>)> {
        static ZONE_CACHE: OnceLock<Box<[OnceLock<CachedZone>]>> = OnceLock::new();
        let slots = ZONE_CACHE.get_or_init(|| {
            let layout = layout();
            (0..layout.zone_count)
                .map(|_| OnceLock::new())
                .collect::<Vec<_>>()
                .into_boxed_slice()
        });
        let slot = slots.get(index)?;
        let cached = if let Some(cached) = slot.get() {
            *cached
        } else {
            *slot.get_or_init(|| {
                let layout = layout();
                let (_, _, trans_id, future_id) = zone_record(layout, index);
                CachedZone {
                    transitions: decode_transitions(layout, trans_id),
                    future: decode_future(layout, future_id),
                }
            })
        };
        Some((cached.transitions, cached.future))
    }

    pub(super) fn lookup(key: &str) -> Option<(&'static [Transition], Option<FutureRule>)> {
        lookup_by_index(index_of(key)?)
    }
}
#[derive(Clone)]
enum ZoneStore {
    #[cfg(feature = "compiled_data")]
    Compiled,
    Dynamic(Arc<BTreeMap<String, Zone>>),
}
impl ZoneStore {
    fn contains_key(&self, key: &str) -> bool {
        match self {
            #[cfg(feature = "compiled_data")]
            Self::Compiled => compiled::index_of(key).is_some(),
            Self::Dynamic(zones) => zones.contains_key(key),
        }
    }
    fn zone_name(&self, key: &str) -> Option<&str> {
        match self {
            #[cfg(feature = "compiled_data")]
            Self::Compiled => compiled::name(key),
            Self::Dynamic(zones) => zones.get(key).map(|zone| zone.name.as_str()),
        }
    }
    fn lookup_zone(&self, zone: &TimeZone) -> Option<(&[Transition], Option<FutureRule>)> {
        match self {
            #[cfg(feature = "compiled_data")]
            Self::Compiled => zone
                .compiled_index
                .and_then(compiled::lookup_by_index)
                .or_else(|| compiled::lookup(zone.data_identifier())),
            Self::Dynamic(zones) => {
                let lookup = zone.data_identifier();
                if lookup.is_ascii() && lookup.len() <= 64 {
                    let mut buf = [0u8; 64];
                    for (dst, src) in buf[..lookup.len()].iter_mut().zip(lookup.bytes()) {
                        *dst = src.to_ascii_uppercase();
                    }
                    // SAFETY: all bytes are ASCII.
                    let key = unsafe { std::str::from_utf8_unchecked(&buf[..lookup.len()]) };
                    let zone = zones.get(key)?;
                    Some((&zone.transitions, zone.future))
                } else {
                    let key = lookup.to_ascii_uppercase();
                    let zone = zones.get(&key)?;
                    Some((&zone.transitions, zone.future))
                }
            }
        }
    }
}
struct State {
    zones: ZoneStore,
    default: Option<String>,
    host_time_zone: Option<String>,
}
#[derive(Debug, Clone)]
pub struct TimeZone {
    name: String,
    fixed: Option<i32>,
    target: Option<String>,
    #[cfg(feature = "compiled_data")]
    compiled_index: Option<usize>,
}
impl PartialEq for TimeZone {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.fixed == other.fixed && self.target == other.target
    }
}
impl Eq for TimeZone {}
impl TimeZone {
    // Proposal comparison §15.4.1 steps 32.c and 34: Expose the resolved zone spelling.
    pub fn identifier(&self) -> &str {
        &self.name
    }
    // Proposal comparison §15.6.4 step 16.e.iv: Supply the zone data key for localized names.
    pub fn data_identifier(&self) -> &str {
        self.target.as_deref().unwrap_or(&self.name)
    }
    #[inline]
    pub(crate) fn fixed_offset(&self) -> Option<i32> {
        self.fixed
    }
}
#[derive(Clone)]
pub struct TimeZoneRegistry {
    state: Arc<RwLock<State>>,
    generation: Arc<AtomicU64>,
}
impl Default for TimeZoneRegistry {
    fn default() -> Self {
        Self {
            state: Arc::new(RwLock::new(State {
                zones: ZoneStore::Dynamic(Arc::new(BTreeMap::new())),
                default: None,
                host_time_zone: None,
            })),
            generation: Arc::new(AtomicU64::new(0)),
        }
    }
}
// Proposal comparison §15.4.1 step 28.b.i: Supply the UTC fallback used by the Intl registry.
fn utc() -> TimeZone {
    TimeZone {
        name: "UTC".into(),
        fixed: None,
        target: None,
        #[cfg(feature = "compiled_data")]
        compiled_index: None,
    }
}
// Proposal comparison §15.4.1 step 32.c and §15.6.23 step 2.b: Keep the zone spelling and data target.
fn named(name: String, target: String) -> TimeZone {
    let fixed = (target == "UTC" || target == "Etc/UTC" || target == "Etc/GMT").then_some(0);
    #[cfg(feature = "compiled_data")]
    let compiled_index = if fixed.is_none() {
        compiled::index_of(&target)
    } else {
        None
    };
    let target = (name != target).then_some(target);
    TimeZone {
        name,
        fixed,
        target,
        #[cfg(feature = "compiled_data")]
        compiled_index,
    }
}
struct ZoneIdentifiers {
    links: BTreeMap<String, (String, String)>,
    primary: BTreeMap<String, String>,
}

// ECMA-402 §6.5.1 keeps primary identifiers separate from transition data links.
// https://tc39.es/ecma402/#sup-availablenamedtimezoneidentifiers
fn identifiers() -> &'static ZoneIdentifiers {
    #[derive(Deserialize)]
    struct RawIdentifiers {
        links: BTreeMap<String, String>,
        primary: BTreeMap<String, String>,
    }
    static IDENTIFIERS: OnceLock<ZoneIdentifiers> = OnceLock::new();
    IDENTIFIERS.get_or_init(|| {
        let raw: RawIdentifiers =
            serde_json::from_str(include_str!(env!("FORMATJS_TIMEZONE_LINKS")))
                .expect("generated IANA timezone identities");
        let mut links = BTreeMap::new();
        for target in raw.links.values() {
            links.insert(
                target.to_ascii_uppercase(),
                (target.clone(), target.clone()),
            );
        }
        for (alias, target) in raw.links {
            links.insert(alias.to_ascii_uppercase(), (alias, target));
        }
        ZoneIdentifiers {
            links,
            primary: raw.primary,
        }
    })
}

// ECMA-262 §21.4.1.24 steps 2–3 ask the host for its current zone.
// Bare POSIX runtimes can use a TZ setting or a zoneinfo link.
// https://tc39.es/ecma262/#sec-systemtimezoneidentifier
fn system_time_zone_name() -> Option<String> {
    if let Some(zone) = std::env::var_os("TZ") {
        return zone.into_string().ok();
    }
    #[cfg(unix)]
    if let Ok(link) = std::fs::read_link("/etc/localtime") {
        let path = link.to_str()?;
        if path.contains("/zoneinfo/") {
            return Some(path.to_owned());
        }
    }
    None
}

fn time_zone_identifier(value: &str) -> &str {
    let value = value.strip_prefix(':').unwrap_or(value);
    let Some((_, zone)) = value.rsplit_once("/zoneinfo/") else {
        return value;
    };
    zone.strip_prefix("posix/")
        .or_else(|| zone.strip_prefix("right/"))
        .unwrap_or(zone)
}
// ECMA-402 §§11.1.2 step 19 and 11.1.3: parse minute offsets and normalize their identifiers.
// https://tc39.es/ecma402/#sec-createdatetimeformat
// https://tc39.es/ecma402/#sec-formatoffsettimezoneidentifier
fn offset_zone(value: &str) -> Result<TimeZone, Error> {
    let bytes = value.as_bytes();
    let (hours, minutes) = match bytes {
        [b'+' | b'-', h1, h2] => ([*h1, *h2], [b'0', b'0']),
        [b'+' | b'-', h1, h2, m1, m2] => ([*h1, *h2], [*m1, *m2]),
        [b'+' | b'-', h1, h2, b':', m1, m2] => ([*h1, *h2], [*m1, *m2]),
        _ => return Err(Error::InvalidTimeZone),
    };
    if !hours.iter().chain(minutes.iter()).all(u8::is_ascii_digit) {
        return Err(Error::InvalidTimeZone);
    }
    let hours = (hours[0] - b'0') * 10 + hours[1] - b'0';
    let minutes = (minutes[0] - b'0') * 10 + minutes[1] - b'0';
    if hours > 23 || minutes > 59 {
        return Err(Error::InvalidTimeZone);
    }
    let mut seconds = i32::from(hours) * 3600 + i32::from(minutes) * 60;
    if bytes[0] == b'-' {
        seconds = -seconds;
    }
    let sign = if seconds < 0 { '-' } else { '+' };
    Ok(TimeZone {
        name: format!("{sign}{hours:02}:{minutes:02}"),
        fixed: Some(seconds),
        target: None,
        #[cfg(feature = "compiled_data")]
        compiled_index: None,
    })
}

// Proposal comparison §15.6.23 step 2.b: Supply fixed offsets for supported named Etc/GMT zones.
fn etc_gmt_zone(value: &str) -> Option<TimeZone> {
    let suffix = value.strip_prefix("ETC/GMT")?;
    if suffix.len() < 2 {
        return None;
    }
    let (sign, hours_text) = suffix.split_at(1);
    let hours: u8 = hours_text.parse().ok()?;
    if hours.to_string() != hours_text || hours == 0 {
        return None;
    }
    // IANA Etc/GMT signs are opposite UTC offset signs.
    let seconds = match sign {
        "+" if hours <= 12 => -i32::from(hours) * 3600,
        "-" if hours <= 14 => i32::from(hours) * 3600,
        _ => return None,
    };
    Some(TimeZone {
        name: format!("Etc/GMT{sign}{hours}"),
        fixed: Some(seconds),
        target: None,
        #[cfg(feature = "compiled_data")]
        compiled_index: None,
    })
}
// Proposal comparison §15.6.23 step 2.b: Decode ordered transition data for offset lookup.
fn decode(mut data: PackedData) -> Result<BTreeMap<String, Zone>, Error> {
    let abbreviations: Vec<&str> = data.abbrvs.split('|').collect();
    let offsets: Vec<i32> = if data.offsets.is_empty() {
        Vec::new()
    } else {
        data.offsets
            .split('|')
            .map(|value| i32::from_str_radix(value, 36).map_err(|_| Error::InvalidTimeZoneData))
            .collect::<Result<_, _>>()?
    };
    let mut result = BTreeMap::new();
    for packed in data.zones {
        let mut fields = packed.split('|');
        let name = fields.next().ok_or(Error::InvalidTimeZoneData)?;
        if name.is_empty() || !name.is_ascii() {
            return Err(Error::InvalidTimeZoneData);
        }
        let mut transitions: Vec<Transition> = Vec::new();
        for field in fields {
            let [timestamp, abbreviation, offset, dst]: [&str; 4] = field
                .split(',')
                .collect::<Vec<_>>()
                .try_into()
                .map_err(|_| Error::InvalidTimeZoneData)?;
            let seconds = if timestamp.is_empty() && transitions.is_empty() {
                i64::MIN
            } else {
                i64::from_str_radix(timestamp, 36).map_err(|_| Error::InvalidTimeZoneData)?
            };
            let abbreviation: usize = abbreviation
                .parse()
                .map_err(|_| Error::InvalidTimeZoneData)?;
            let offset: usize = offset.parse().map_err(|_| Error::InvalidTimeZoneData)?;
            if abbreviation >= abbreviations.len()
                || offset >= offsets.len()
                || !matches!(dst, "0" | "1")
            {
                return Err(Error::InvalidTimeZoneData);
            }
            if transitions
                .last()
                .is_some_and(|previous| previous.seconds >= seconds)
            {
                return Err(Error::InvalidTimeZoneData);
            }
            transitions.push(Transition {
                seconds,
                offset: TimeZoneOffset {
                    seconds: offsets[offset],
                    in_dst: dst == "1",
                },
            });
        }
        if transitions
            .first()
            .is_none_or(|first| first.seconds != i64::MIN)
        {
            return Err(Error::InvalidTimeZoneData);
        }
        let key = name.to_ascii_uppercase();
        let future = data.future.remove(name);
        if future.as_ref().is_some_and(|rule| !rule.valid()) {
            return Err(Error::InvalidTimeZoneData);
        }
        if result
            .insert(
                key,
                Zone {
                    name: name.into(),
                    transitions,
                    future,
                },
            )
            .is_some()
        {
            return Err(Error::InvalidTimeZoneData);
        }
    }
    if !data.future.is_empty() {
        return Err(Error::InvalidTimeZoneData);
    }
    Ok(result)
}
impl TimeZoneRegistry {
    #[cfg(feature = "compiled_data")]
    // Proposal comparison §15.6.23 step 2.b: Install the compiled Intl timezone data.
    pub fn with_compiled_data() -> Self {
        Self {
            state: Arc::new(RwLock::new(State {
                zones: ZoneStore::Compiled,
                default: None,
                host_time_zone: None,
            })),
            generation: Arc::new(AtomicU64::new(0)),
        }
    }

    #[inline]
    pub(crate) fn generation(&self) -> u64 {
        self.generation.load(Ordering::Relaxed)
    }

    // Proposal comparison §15.6.23 step 2.b: Replace Intl offset data after successful decode.
    pub fn load_json(&self, json: &str) -> Result<(), Error> {
        let packed = serde_json::from_str(json).map_err(|_| Error::InvalidTimeZoneData)?;
        let zones = decode(packed)?;
        // JS __addTZData replaces the entire map, including already-used zones.
        self.state.write().expect("time zone registry").zones = ZoneStore::Dynamic(Arc::new(zones));
        self.generation.fetch_add(1, Ordering::Release);
        Ok(())
    }
    // Proposal comparison §15.6.23 step 2.b: Capture the map used by offset lookup.
    pub fn snapshot(&self) -> TimeZoneSnapshot {
        TimeZoneSnapshot {
            zones: self.state.read().expect("time zone registry").zones.clone(),
        }
    }
    // Proposal comparison §15.4.1 step 32.a: Resolve an Intl zone against a captured map.
    pub fn resolve(&self, value: &str) -> Result<TimeZone, Error> {
        self.snapshot().resolve(value)
    }
    // ECMA-402 §11.1.2 step 18 uses the current system zone by default.
    // https://tc39.es/ecma402/#sec-createdatetimeformat
    // ECMA-262 §21.4.1.24 returns UTC when only UTC is available.
    // https://tc39.es/ecma262/#sec-systemtimezoneidentifier
    pub fn default_time_zone(&self) -> TimeZone {
        let state = self.state.read().expect("time zone registry");
        let snapshot = TimeZoneSnapshot {
            zones: state.zones.clone(),
        };
        // Re-resolve the override because the active pack may have changed.
        if let Some(zone) = state
            .default
            .as_deref()
            .and_then(|name| snapshot.resolve(name).ok())
        {
            return zone;
        }
        state
            .host_time_zone
            .as_deref()
            .and_then(|name| snapshot.resolve_system_zone(name))
            .or_else(|| {
                let name = system_time_zone_name()?;
                snapshot.resolve_system_zone(time_zone_identifier(&name))
            })
            .unwrap_or_else(utc)
    }
    pub fn set_default_time_zone(&self, value: Option<&str>) -> Result<(), Error> {
        let mut state = self.state.write().expect("time zone registry");
        let snapshot = TimeZoneSnapshot {
            zones: state.zones.clone(),
        };
        state.default = value
            .map(|name| snapshot.resolve(name).map(|zone| zone.name))
            .transpose()?;
        Ok(())
    }
    pub(crate) fn set_host_time_zone(&self, name: String) {
        self.state
            .write()
            .expect("time zone registry")
            .host_time_zone = (!name.is_empty()).then_some(name);
    }
    // Proposal comparison §15.6.23 steps 1.a and 2.b: Look up the offset in a captured map.
    pub fn offset_at(&self, zone: &TimeZone, epoch_nanoseconds: i128) -> TimeZoneOffset {
        self.snapshot().offset_at(zone, epoch_nanoseconds)
    }
    // Proposal comparison §15.6.23 step 3: Delegate local-time projection with a captured zone map.
    pub fn local_time(
        &self,
        zone: &TimeZone,
        epoch_nanoseconds: i128,
    ) -> Result<(CivilDateTime, TimeZoneOffset), Error> {
        self.snapshot().local_time(zone, epoch_nanoseconds)
    }

    pub(crate) fn offset_interval_at_seconds(
        &self,
        zone: &TimeZone,
        seconds: i64,
    ) -> (u64, OffsetInterval) {
        let state = self.state.read().expect("time zone registry");
        let generation = self.generation.load(Ordering::Acquire);
        let interval = offset_interval_in_store(&state.zones, zone, seconds);
        (generation, interval)
    }
}

fn offset_interval_in_store(zones: &ZoneStore, zone: &TimeZone, seconds: i64) -> OffsetInterval {
    if let Some(fixed) = zone.fixed {
        return OffsetInterval {
            start_sec: i64::MIN,
            end_sec: i64::MAX,
            offset: TimeZoneOffset {
                seconds: fixed,
                in_dst: false,
            },
        };
    }
    let Some((transitions, future)) = zones.lookup_zone(zone) else {
        return OffsetInterval {
            start_sec: i64::MIN,
            end_sec: i64::MAX,
            offset: TimeZoneOffset {
                seconds: 0,
                in_dst: false,
            },
        };
    };
    if let Some(last) = transitions.last()
        && seconds > last.seconds
    {
        if let Some((start, end, offset)) =
            future.and_then(|rule| rule.offset_interval_at_seconds(seconds))
        {
            return OffsetInterval {
                start_sec: start.max(last.seconds.saturating_add(1)),
                end_sec: end,
                offset,
            };
        }
        return OffsetInterval {
            start_sec: last.seconds,
            end_sec: i64::MAX,
            offset: last.offset,
        };
    }
    let index = transitions.partition_point(|transition| transition.seconds <= seconds);
    let current = transitions[index.saturating_sub(1)];
    let end_sec = if let Some(next) = transitions.get(index) {
        next.seconds
    } else if future.is_some() {
        current.seconds.saturating_add(1)
    } else {
        i64::MAX
    };
    OffsetInterval {
        start_sec: current.seconds,
        end_sec,
        offset: current.offset,
    }
}

#[derive(Clone)]
pub struct TimeZoneSnapshot {
    zones: ZoneStore,
}
impl TimeZoneSnapshot {
    fn resolve_system_zone(&self, name: &str) -> Option<TimeZone> {
        // ECMA-262 §21.4.1.24 prefers the system zone's primary identifier.
        // https://tc39.es/ecma262/#sec-systemtimezoneidentifier
        // A partial pack may have only the host alias's own rows.
        let ids = identifiers();
        ids.links
            .get(&name.to_ascii_uppercase())
            .and_then(|(identifier, _)| ids.primary.get(identifier))
            .and_then(|primary| self.resolve(primary).ok())
            .or_else(|| self.resolve(name).ok())
    }

    // ECMA-402 §11.5.11 steps 1–2 resolve fixed and named offsets.
    // https://tc39.es/ecma402/#sec-tolocaltime
    // ECMA-262 §21.4.1.21 looks up the named offset at the requested instant.
    // https://tc39.es/ecma262/#sec-getnamedtimezoneoffsetnanoseconds
    pub fn offset_at(&self, zone: &TimeZone, epoch_nanoseconds: i128) -> TimeZoneOffset {
        if let Some(seconds) = zone.fixed {
            return TimeZoneOffset {
                seconds,
                in_dst: false,
            };
        }
        let Some((transitions, future)) = self.zones.lookup_zone(zone) else {
            return TimeZoneOffset {
                seconds: 0,
                in_dst: false,
            };
        };
        let seconds = epoch_nanoseconds.div_euclid(1_000_000_000);
        if transitions
            .last()
            .is_some_and(|last| seconds > i128::from(last.seconds))
        {
            if let Some(offset) = future.and_then(|rule| rule.offset_at(epoch_nanoseconds)) {
                return offset;
            }
        }
        let index =
            transitions.partition_point(|transition| i128::from(transition.seconds) <= seconds);
        transitions[index.saturating_sub(1)].offset
    }

    // Proposal comparison §6.3.46 steps 9.a and 10.b: Find the next/previous offset change.
    pub fn transition(&self, zone: &TimeZone, epoch_nanoseconds: i128, next: bool) -> Option<i128> {
        const INSTANT_LIMIT_NS: i128 = 8_640_000_000_000_000_000_000;
        if zone.fixed.is_some()
            || !(-INSTANT_LIMIT_NS..=INSTANT_LIMIT_NS).contains(&epoch_nanoseconds)
        {
            return None;
        }
        let (transitions, future) = self.zones.lookup_zone(zone)?;
        let offset_seconds = |seconds: i64| {
            self.offset_at(zone, i128::from(seconds) * 1_000_000_000)
                .seconds
        };
        let mut best: Option<i128> = None;
        let mut consider = |seconds: i64| -> bool {
            if seconds == i64::MIN {
                return false;
            }
            let raw = i128::from(seconds) * 1_000_000_000;
            if !(-INSTANT_LIMIT_NS..=INSTANT_LIMIT_NS).contains(&raw) {
                return false;
            }
            if if next {
                raw <= epoch_nanoseconds
            } else {
                raw >= epoch_nanoseconds
            } {
                return false;
            }
            if best.is_some_and(|old| if next { raw >= old } else { raw <= old }) {
                return false;
            }
            if offset_seconds(seconds) != offset_seconds(seconds - 1) {
                best = Some(raw);
                return true;
            }
            false
        };
        let finite = transitions.get(1..).unwrap_or(&[]);
        let index = finite.partition_point(|event| {
            i128::from(event.seconds) * 1_000_000_000 <= epoch_nanoseconds
        });
        if next {
            for event in &finite[index..] {
                if consider(event.seconds) {
                    break;
                }
            }
        } else {
            for event in finite[..index].iter().rev() {
                if consider(event.seconds) {
                    break;
                }
            }
        }
        let cutoff = transitions.last().map_or(i64::MIN, |last| last.seconds);
        if future.is_some()
            && cutoff != i64::MIN
            && let Some(seam) = cutoff.checked_add(1)
        {
            consider(seam);
        }
        let explicit = best;
        let Some(future) = future else {
            return best;
        };
        let Some(daylight) = future.daylight_offset() else {
            return best;
        };
        let seconds = epoch_nanoseconds.div_euclid(1_000_000_000);
        if daylight == future.standard_offset()
            || (!next && seconds < i128::from(cutoff))
            || (next && explicit.is_some())
        {
            return best;
        }
        let year = year_from_seconds(seconds as i64);
        let edge = if cutoff == i64::MIN {
            year
        } else {
            year_from_seconds(cutoff)
        };
        let start_year = if next { year.max(edge) } else { year };
        let mut recurring: Option<i128> = None;
        for distance in -1..=401 {
            let y = start_year + if next { distance } else { -distance };
            let Some((begin, end)) = future.events(y) else {
                continue;
            };
            for event in [begin, end] {
                if event <= cutoff {
                    continue;
                }
                let raw = i128::from(event) * 1_000_000_000;
                if !(-INSTANT_LIMIT_NS..=INSTANT_LIMIT_NS).contains(&raw) {
                    continue;
                }
                if (if next {
                    raw > epoch_nanoseconds
                } else {
                    raw < epoch_nanoseconds
                }) && recurring.is_none_or(|old| if next { raw < old } else { raw > old })
                    && offset_seconds(event) != offset_seconds(event - 1)
                {
                    recurring = Some(raw);
                }
            }
            if distance >= 1 && recurring.is_some() {
                break;
            }
            if !next && cutoff != i64::MIN && y < edge - 1 {
                break;
            }
        }
        recurring.or(best)
    }
    // ECMA-402 §11.5.11 steps 3–5 add the offset before civil projection.
    pub fn local_time(
        &self,
        zone: &TimeZone,
        epoch_nanoseconds: i128,
    ) -> Result<(CivilDateTime, TimeZoneOffset), Error> {
        let offset = self.offset_at(zone, epoch_nanoseconds);
        let value = epoch_nanoseconds
            .checked_add(i128::from(offset.seconds) * 1_000_000_000)
            .ok_or(Error::InvalidDate)?;
        Ok((CivilDateTime::from_epoch_nanoseconds(value)?, offset))
    }
    // ECMA-402 §11.1.2 steps 19–20 resolves the supplied identifier.
    // https://tc39.es/ecma402/#sec-createdatetimeformat
    // ECMA-402 §§6.1 and 6.5.1–2 match IANA identifiers with ASCII case folding.
    // https://tc39.es/ecma402/#sec-case-sensitivity-and-case-mapping
    // https://tc39.es/ecma402/#sup-availablenamedtimezoneidentifiers
    // https://tc39.es/ecma402/#sec-getavailablenamedtimezoneidentifier
    pub fn resolve(&self, value: &str) -> Result<TimeZone, Error> {
        if !value.is_ascii() {
            return Err(Error::InvalidTimeZone);
        }
        if value.starts_with(['+', '-']) {
            return offset_zone(value);
        }
        if value.eq_ignore_ascii_case("UTC") {
            return Ok(named("UTC".into(), "UTC".into()));
        }
        let mut stack_buf = [0u8; 64];
        let owned_key;
        let key: &str = if value.len() <= stack_buf.len() {
            for (dst, src) in stack_buf[..value.len()].iter_mut().zip(value.bytes()) {
                *dst = src.to_ascii_uppercase();
            }
            // SAFETY: `value` is ASCII, so uppercased bytes are valid UTF-8.
            unsafe { std::str::from_utf8_unchecked(&stack_buf[..value.len()]) }
        } else {
            owned_key = value.to_ascii_uppercase();
            &owned_key
        };
        if let Some(zone) = etc_gmt_zone(key) {
            return Ok(zone);
        }
        if let Some((name, target)) = identifiers().links.get(key) {
            if matches!(target.as_str(), "Etc/UTC" | "Etc/GMT") {
                return Ok(named(name.clone(), "UTC".into()));
            }
            // A pack can include either the IANA link's target or the link's own rows.
            #[cfg(feature = "compiled_data")]
            if matches!(self.zones, ZoneStore::Compiled) {
                if let Some(index) = compiled::index_of(target) {
                    let target_opt = (name != target).then(|| target.clone());
                    return Ok(TimeZone {
                        name: name.clone(),
                        fixed: None,
                        target: target_opt,
                        compiled_index: Some(index),
                    });
                }
                if let Some(index) = compiled::index_of(key) {
                    let target_name = compiled::name(key).expect("compiled zone index");
                    let target_opt = (name != target_name).then(|| target_name.into());
                    return Ok(TimeZone {
                        name: name.clone(),
                        fixed: None,
                        target: target_opt,
                        compiled_index: Some(index),
                    });
                }
                return Err(Error::InvalidTimeZone);
            }
            if self.zones.contains_key(&target.to_ascii_uppercase()) {
                return Ok(named(name.clone(), target.clone()));
            }
            return self
                .zones
                .zone_name(key)
                .map(|target| named(name.clone(), target.into()))
                .ok_or(Error::InvalidTimeZone);
        }
        #[cfg(feature = "compiled_data")]
        if matches!(self.zones, ZoneStore::Compiled) {
            let index = compiled::index_of(key).ok_or(Error::InvalidTimeZone)?;
            let target_name = compiled::name(key).ok_or(Error::InvalidTimeZone)?;
            let fixed = matches!(target_name, "UTC" | "Etc/UTC" | "Etc/GMT").then_some(0);
            return Ok(TimeZone {
                name: target_name.into(),
                fixed,
                target: None,
                compiled_index: if fixed.is_none() { Some(index) } else { None },
            });
        }
        self.zones
            .zone_name(key)
            .map(|target| named(target.into(), target.into()))
            .ok_or(Error::InvalidTimeZone)
    }
}
