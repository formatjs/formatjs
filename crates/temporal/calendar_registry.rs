use crate::{
    CalendarRef, Error,
    calendar::Calendar,
    table_calendar::{TableCalendar, TableCalendarId},
};

/// Arithmetic calendars plus validated caller-owned table providers.
#[derive(Clone, Copy, Debug)]
pub struct CalendarRegistry<'a> {
    tables: [Option<TableCalendar<'a>>; 3],
}
impl<'a> CalendarRegistry<'a> {
    // Proposal comparison §12.3.10 step 4: Build the arithmetic-only registry for calendar resolution.
    pub const fn arithmetic() -> Self {
        Self { tables: [None; 3] }
    }
    // Proposal comparison §12.3.10 step 4: Register one validated table per supported table ID.
    pub fn new(tables: &[TableCalendar<'a>]) -> Result<Self, Error> {
        let mut registry = Self::arithmetic();
        for &table in tables {
            let slot = match table.id() {
                TableCalendarId::Chinese => 0,
                TableCalendarId::Dangi => 1,
                TableCalendarId::IslamicUmmAlQura => 2,
            };
            if registry.tables[slot].replace(table).is_some() {
                return Err(Error::InvalidCalendarData);
            }
        }
        Ok(registry)
    }
    // Proposal comparison §12.3.10 step 4: Resolve aliases and available providers for a typed calendar ID.
    pub fn resolve(&self, identifier: &str) -> Result<CalendarRef<'a>, Error> {
        let identifier = if identifier.eq_ignore_ascii_case("islamicc") {
            "islamic-civil"
        } else if identifier.eq_ignore_ascii_case("ethiopic-amete-alem") {
            "ethioaa"
        } else {
            identifier
        };
        if let Some(calendar) = Calendar::ALL
            .into_iter()
            .find(|calendar| calendar.name().eq_ignore_ascii_case(identifier))
        {
            return Ok(CalendarRef::Arithmetic(calendar));
        }
        let slot = ["chinese", "dangi", "islamic-umalqura"]
            .iter()
            .position(|id| id.eq_ignore_ascii_case(identifier))
            .ok_or(Error::InvalidCalendar)?;
        self.tables[slot]
            .map(CalendarRef::Table)
            .ok_or(Error::MissingCalendarData)
    }
    // Proposal comparison §12.3.10 step 4: Enumerate the providers available for calendar resolution.
    pub fn calendars(self) -> impl Iterator<Item = CalendarRef<'a>> {
        Calendar::ALL
            .into_iter()
            .map(CalendarRef::Arithmetic)
            .chain(self.tables.into_iter().flatten().map(CalendarRef::Table))
    }
    // Proposal comparison §13.36 steps 2.a–2.c and §12.3.10 step 4: Resolve the parsed calendar annotation or ISO default.
    pub(crate) fn for_string(&self, value: &str) -> Result<CalendarRef<'a>, Error> {
        self.resolve(crate::parse::calendar_annotation(value).unwrap_or("iso8601"))
    }
}
impl Default for CalendarRegistry<'_> {
    fn default() -> Self {
        Self::arithmetic()
    }
}
impl CalendarRegistry<'static> {
    /// Validate compiled packs once when creating a context; reuse this registry.
    #[cfg(feature = "compiled_calendars")]
    // Proposal comparison §12.3.26 step 2: Validate the compiled table providers before calendar projection.
    pub fn compiled() -> Result<Self, Error> {
        static COMPILED: std::sync::OnceLock<Result<CalendarRegistry<'static>, ()>> =
            std::sync::OnceLock::new();
        static CHINESE: std::sync::OnceLock<Result<OwnedLunisolar, ()>> =
            std::sync::OnceLock::new();
        static DANGI: std::sync::OnceLock<Result<OwnedLunisolar, ()>> = std::sync::OnceLock::new();

        COMPILED
            .get_or_init(|| {
                let chinese = CHINESE
                    .get_or_init(|| OwnedLunisolar::decompress(&data::CHINESE))
                    .as_ref()
                    .map_err(|&()| ())?;
                let dangi = DANGI
                    .get_or_init(|| OwnedLunisolar::decompress(&data::DANGI))
                    .as_ref()
                    .map_err(|&()| ())?;
                Self::new(&[
                    TableCalendar::lunisolar(TableCalendarId::Chinese, chinese.as_data())
                        .map_err(|_| ())?,
                    TableCalendar::lunisolar(TableCalendarId::Dangi, dangi.as_data())
                        .map_err(|_| ())?,
                    TableCalendar::umm_al_qura(data::UMM_AL_QURA).map_err(|_| ())?,
                ])
                .map_err(|_| ())
            })
            .as_ref()
            .copied()
            .map_err(|&()| Error::InvalidCalendarData)
    }
}
#[cfg(feature = "compiled_calendars")]
struct CompressedLunisolarData {
    first_year: i32,
    start_day: i64,
    end_day: i64,
    dictionary: &'static [u32],
    years_zlib: &'static [u8],
}
#[cfg(feature = "compiled_calendars")]
struct OwnedLunisolar {
    first_year: i32,
    end_day: i64,
    checkpoints: std::vec::Vec<i64>,
    month_checkpoints: std::vec::Vec<i64>,
    dictionary: &'static [u32],
    years: std::string::String,
}
#[cfg(feature = "compiled_calendars")]
impl OwnedLunisolar {
    fn decompress(raw: &CompressedLunisolarData) -> Result<Self, ()> {
        const CHECKPOINT_STRIDE: usize = 64;
        let inflated =
            miniz_oxide::inflate::decompress_to_vec_zlib(raw.years_zlib).map_err(|_| ())?;
        let years = std::string::String::from_utf8(inflated).map_err(|_| ())?;
        let bytes = years.as_bytes();
        if bytes.is_empty() || bytes.len() % 2 != 0 {
            return Err(());
        }
        let year_count = bytes.len() / 2;
        let checkpoint_count = year_count.div_ceil(CHECKPOINT_STRIDE);
        let mut checkpoints = std::vec::Vec::with_capacity(checkpoint_count);
        let mut month_checkpoints = std::vec::Vec::with_capacity(checkpoint_count);
        let mut day = raw.start_day;
        let mut months: i64 = 0;
        for index in 0..year_count {
            if index % CHECKPOINT_STRIDE == 0 {
                checkpoints.push(day);
                month_checkpoints.push(months);
            }
            let hi = b64_digit(bytes[index * 2])?;
            let lo = b64_digit(bytes[index * 2 + 1])?;
            let packed = *raw.dictionary.get((hi << 6) | lo).ok_or(())?;
            let month_count = if (packed >> 13) == 0 { 12 } else { 13 };
            day += month_count * 29 + i64::from((packed & 8191).count_ones());
            months += month_count;
        }
        Ok(Self {
            first_year: raw.first_year,
            end_day: raw.end_day,
            checkpoints,
            month_checkpoints,
            dictionary: raw.dictionary,
            years,
        })
    }

    fn as_data(&'static self) -> crate::table_calendar::LunisolarData<'static> {
        crate::table_calendar::LunisolarData {
            first_year: self.first_year,
            end_day: self.end_day,
            checkpoints: &self.checkpoints,
            month_checkpoints: &self.month_checkpoints,
            dictionary: self.dictionary,
            years: &self.years,
        }
    }
}
#[cfg(feature = "compiled_calendars")]
fn b64_digit(byte: u8) -> Result<usize, ()> {
    match byte {
        b'A'..=b'Z' => Ok(usize::from(byte - b'A')),
        b'a'..=b'z' => Ok(usize::from(byte - b'a') + 26),
        b'0'..=b'9' => Ok(usize::from(byte - b'0') + 52),
        b'-' => Ok(62),
        b'_' => Ok(63),
        _ => Err(()),
    }
}
#[cfg(feature = "compiled_calendars")]
mod data {
    use super::CompressedLunisolarData;
    use crate::table_calendar::UmmAlQuraData;
    include!(env!("FORMATJS_TEMPORAL_CALENDARS"));
}
