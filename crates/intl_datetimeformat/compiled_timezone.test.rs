use formatjs_intl_datetimeformat::{
    Runtime,
    timezone::{TimeZoneOffset, TimeZoneRegistry},
};

#[test]
fn compiled_timezones_resolve_and_compute_offsets_without_json_load() {
    let registry = TimeZoneRegistry::with_compiled_data();

    let ny = registry.resolve("America/New_York").unwrap();
    assert_eq!(ny.identifier(), "America/New_York");

    // 2024-01-15T12:00:00Z -> EST (-05:00, not DST)
    let winter = 1_705_320_000_000_000_000i128;
    assert_eq!(
        registry.offset_at(&ny, winter),
        TimeZoneOffset {
            seconds: -18_000,
            in_dst: false,
        }
    );

    // 2024-07-15T12:00:00Z -> EDT (-04:00, DST)
    let summer = 1_721_044_800_000_000_000i128;
    assert_eq!(
        registry.offset_at(&ny, summer),
        TimeZoneOffset {
            seconds: -14_400,
            in_dst: true,
        }
    );

    // Distant future (2500-07-15T12:00:00Z) exercises static FutureRule.
    let future_summer = 16_742_116_800_000_000_000i128;
    assert_eq!(
        registry.offset_at(&ny, future_summer),
        TimeZoneOffset {
            seconds: -14_400,
            in_dst: true,
        }
    );

    // Alias resolves through compiled table.
    let eastern = registry.resolve("US/Eastern").unwrap();
    assert_eq!(eastern.identifier(), "US/Eastern");
    assert_eq!(registry.offset_at(&eastern, summer).seconds, -14_400);

    // Runtime::with_compiled_data exposes compiled IANA zones immediately.
    let runtime = Runtime::with_compiled_data();
    runtime
        .time_zones()
        .set_default_time_zone(Some("Asia/Tokyo"))
        .unwrap();
    assert_eq!(
        runtime.time_zones().default_time_zone().identifier(),
        "Asia/Tokyo"
    );
}

#[test]
fn load_json_overrides_compiled_timezones() {
    let registry = TimeZoneRegistry::with_compiled_data();
    assert!(registry.resolve("America/New_York").is_ok());

    // Replacing with a minimal pack drops unmentioned zones, matching __addTZData.
    registry
        .load_json(r#"{"abbrvs":"UTC","offsets":"0","zones":["Etc/UTC|,0,0,0"]}"#)
        .unwrap();
    assert!(registry.resolve("America/New_York").is_err());
    assert!(registry.resolve("UTC").is_ok());
}
