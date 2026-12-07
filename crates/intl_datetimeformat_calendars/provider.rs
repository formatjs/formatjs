use crate::arithmetic::Calendar;
use crate::tables::{Lunisolar, LunisolarRaw, UmmAlQura, UmmRaw};
use formatjs_intl_datetimeformat::{
    Error, Runtime,
    calendar::{CalendarFields, CalendarProvider},
};
use serde::Deserialize;
use std::sync::Arc;
#[cfg(feature = "compiled_data")]
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(tag = "calendar", rename_all = "kebab-case", deny_unknown_fields)]
enum RawProvider {
    Buddhist {},
    Coptic {},
    Ethiopic {},
    Ethioaa {},
    Roc {},
    Japanese {},
    Indian {},
    IslamicCivil {},
    IslamicTbla {},
    Persian {},
    Hebrew {},
    IslamicUmalqura { data: UmmRaw },
    Chinese { data: LunisolarRaw },
    Dangi { data: LunisolarRaw },
}
enum Implementation {
    Arithmetic(Calendar),
    UmmAlQura(UmmAlQura),
    Lunisolar(Lunisolar),
    #[cfg(feature = "compiled_data")]
    LazyUmmAlQura {
        data: &'static [u8],
        table: OnceLock<Result<UmmAlQura, Error>>,
    },
    #[cfg(feature = "compiled_data")]
    LazyLunisolar {
        data: &'static [u8],
        table: OnceLock<Result<Lunisolar, Error>>,
    },
}
pub struct Provider {
    name: &'static str,
    implementation: Implementation,
}
impl Provider {
    // Proposal comparison §15.6.23 step 5.a: Supply an arithmetic calendar projection provider.
    pub fn arithmetic(name: &str) -> Result<Self, Error> {
        let calendar = Calendar::from_name(name)
            .filter(|value| {
                value.name() == name && !matches!(value, Calendar::Iso8601 | Calendar::Gregory)
            })
            .ok_or(Error::MissingCalendar)?;
        Ok(Self {
            name: calendar.name(),
            implementation: Implementation::Arithmetic(calendar),
        })
    }
    // Proposal comparison §15.6.23 step 5.a: Decode arithmetic or table calendar projection data.
    pub fn from_json(json: &str) -> Result<Self, Error> {
        let data: RawProvider = serde_json::from_str(json).map_err(|_| Error::InvalidLocaleData)?;
        Ok(match data {
            RawProvider::IslamicUmalqura { data } => Self {
                name: "islamic-umalqura",
                implementation: Implementation::UmmAlQura(UmmAlQura::new(data)?),
            },
            RawProvider::Chinese { data } => Self {
                name: "chinese",
                implementation: Implementation::Lunisolar(Lunisolar::new(data)?),
            },
            RawProvider::Dangi { data } => Self {
                name: "dangi",
                implementation: Implementation::Lunisolar(Lunisolar::new(data)?),
            },
            data => {
                let calendar = match data {
                    RawProvider::Buddhist {} => Calendar::Buddhist,
                    RawProvider::Coptic {} => Calendar::Coptic,
                    RawProvider::Ethiopic {} => Calendar::Ethiopic,
                    RawProvider::Ethioaa {} => Calendar::Ethioaa,
                    RawProvider::Roc {} => Calendar::Roc,
                    RawProvider::Japanese {} => Calendar::Japanese,
                    RawProvider::Indian {} => Calendar::Indian,
                    RawProvider::IslamicCivil {} => Calendar::IslamicCivil,
                    RawProvider::IslamicTbla {} => Calendar::IslamicTabular,
                    RawProvider::Persian {} => Calendar::Persian,
                    RawProvider::Hebrew {} => Calendar::Hebrew,
                    _ => unreachable!(),
                };
                Self {
                    name: calendar.name(),
                    implementation: Implementation::Arithmetic(calendar),
                }
            }
        })
    }
    #[cfg(feature = "compiled_data")]
    pub(crate) fn lazy_umm_alqura(data: &'static [u8]) -> Self {
        Self {
            name: "islamic-umalqura",
            implementation: Implementation::LazyUmmAlQura {
                data,
                table: OnceLock::new(),
            },
        }
    }
    #[cfg(feature = "compiled_data")]
    pub(crate) fn lazy_lunisolar(name: &'static str, data: &'static [u8]) -> Self {
        Self {
            name,
            implementation: Implementation::LazyLunisolar {
                data,
                table: OnceLock::new(),
            },
        }
    }
    pub fn name(&self) -> &str {
        self.name
    }
    // Proposal comparison §15.6.23 step 5.a: Install the provider used for calendar field projection.
    pub fn register(self, runtime: &Runtime) {
        runtime.register_calendar(self.name.into(), Arc::new(self));
    }
}
impl CalendarProvider for Provider {
    // Proposal comparison §15.6.23 step 5.a: Dispatch shifted milliseconds to the chosen calendar provider.
    fn date_from_time(&self, milliseconds: i64) -> Result<CalendarFields, Error> {
        match &self.implementation {
            Implementation::Arithmetic(calendar) => calendar.date_from_time(milliseconds),
            Implementation::UmmAlQura(data) => data.date_from_time(milliseconds),
            Implementation::Lunisolar(data) => data.date_from_time(milliseconds),
            #[cfg(feature = "compiled_data")]
            Implementation::LazyUmmAlQura { data, table } => {
                let data = table
                    .get_or_init(|| match decode_raw_provider(data)? {
                        RawProvider::IslamicUmalqura { data } => UmmAlQura::new(data),
                        _ => Err(Error::InvalidLocaleData),
                    })
                    .as_ref()
                    .map_err(|&error| error)?;
                data.date_from_time(milliseconds)
            }
            #[cfg(feature = "compiled_data")]
            Implementation::LazyLunisolar { data, table } => {
                let data = table
                    .get_or_init(|| decode_lunisolar(data))
                    .as_ref()
                    .map_err(|&error| error)?;
                data.date_from_time(milliseconds)
            }
        }
    }
}

#[cfg(feature = "compiled_data")]
fn decode_lunisolar(raw: &[u8]) -> Result<Lunisolar, Error> {
    if raw.first() == Some(&0x78) {
        let decompressed = miniz_oxide::inflate::decompress_to_vec_zlib(raw)
            .map_err(|_| Error::InvalidLocaleData)?;
        if decompressed.starts_with(b"FCL1") {
            return Lunisolar::from_binary(&decompressed);
        }
        match serde_json::from_slice(&decompressed).map_err(|_| Error::InvalidLocaleData)? {
            RawProvider::Chinese { data } | RawProvider::Dangi { data } => Lunisolar::new(data),
            _ => Err(Error::InvalidLocaleData),
        }
    } else if raw.starts_with(b"FCL1") {
        Lunisolar::from_binary(raw)
    } else {
        match serde_json::from_slice(raw).map_err(|_| Error::InvalidLocaleData)? {
            RawProvider::Chinese { data } | RawProvider::Dangi { data } => Lunisolar::new(data),
            _ => Err(Error::InvalidLocaleData),
        }
    }
}

#[cfg(feature = "compiled_data")]
fn decode_raw_provider(raw: &[u8]) -> Result<RawProvider, Error> {
    if raw.first() == Some(&0x78) {
        let decompressed = miniz_oxide::inflate::decompress_to_vec_zlib(raw)
            .map_err(|_| Error::InvalidLocaleData)?;
        serde_json::from_slice(&decompressed).map_err(|_| Error::InvalidLocaleData)
    } else {
        serde_json::from_slice(raw).map_err(|_| Error::InvalidLocaleData)
    }
}
