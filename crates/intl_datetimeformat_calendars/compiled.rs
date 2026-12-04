use crate::Provider;
use formatjs_intl_datetimeformat::{Error, Runtime};

const ARITHMETIC_CALENDARS: [&str; 11] = [
    "buddhist",
    "coptic",
    "ethioaa",
    "ethiopic",
    "hebrew",
    "indian",
    "islamic-civil",
    "islamic-tbla",
    "japanese",
    "persian",
    "roc",
];

// Proposal comparison §15.6.23 step 5.a: Install compiled calendar projection providers.
// Arithmetic calendars need no table data; table-driven calendars defer JSON decoding
// until their first date_from_time() call.
pub(crate) fn register(runtime: &Runtime) -> Result<(), Error> {
    for name in ARITHMETIC_CALENDARS {
        Provider::arithmetic(name)?.register(runtime);
    }
    Provider::lazy_lunisolar("chinese", include_bytes!(env!("FORMATJS_CALENDAR_CHINESE")))
        .register(runtime);
    Provider::lazy_lunisolar("dangi", include_bytes!(env!("FORMATJS_CALENDAR_DANGI")))
        .register(runtime);
    Provider::lazy_umm_alqura(include_bytes!(env!("FORMATJS_CALENDAR_ISLAMIC_UMALQURA")))
        .register(runtime);
    Ok(())
}
