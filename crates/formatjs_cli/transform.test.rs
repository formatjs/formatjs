use formatjs_cli::transform::{TransformOptions, collect_messages, generate_ids, print_messages};

fn transform(source: &str, options: &TransformOptions) -> Option<String> {
    let mut messages = collect_messages(source, "test.tsx", options).unwrap();
    generate_ids(&mut messages, "[sha512:contenthash:base64:6]", "test.tsx").unwrap();
    print_messages(source, &messages, options)
        .unwrap()
        .map(|output| output.code)
}

fn mappings(source: &str, options: &TransformOptions) -> String {
    let messages = collect_messages(source, "test.tsx", options).unwrap();
    print_messages(source, &messages, options)
        .unwrap()
        .unwrap()
        .mappings
        .unwrap()
}

#[test]
fn rewrites_objects_and_jsx() {
    let options = TransformOptions::default();
    for (source, expected) in [
        (
            "$t({defaultMessage: 'Hi', description: 'd'})",
            "$t({id: \"14NbUt\", defaultMessage: 'Hi',})",
        ),
        (
            "<FormattedMessage id='a' description='d' defaultMessage='Hi' />",
            "<FormattedMessage id=\"a\" defaultMessage='Hi' />",
        ),
        (
            "$t({'id': 'a', ['description']: 'd'})",
            "$t({'id': \"a\",})",
        ),
        (
            "const id = 'a'; $t({id})",
            "const id = 'a'; $t({id: \"a\"})",
        ),
    ] {
        assert_eq!(transform(source, &options).as_deref(), Some(expected));
    }
    assert_eq!(transform("$t(message)", &options), None);
}

#[test]
fn merges_overlapping_removals() {
    let options = TransformOptions {
        remove_default_message: true,
        ..Default::default()
    };
    for source in [
        "$t({id: 'a',\n  description: 'd',\n  defaultMessage: 'Hi',\n})",
        "$t({id: 'a',\n  defaultMessage: 'Hi',\n  description: 'd',\n})",
    ] {
        assert_eq!(
            transform(source, &options).as_deref(),
            Some("$t({id: \"a\",\n})")
        );
    }
}

#[test]
fn drops_edits_inside_replaced_expressions() {
    let options = TransformOptions {
        ast: true,
        ..Default::default()
    };
    assert_eq!(
        transform(
            "$t({id: 'a', defaultMessage: true ? 'Hi' : () => $t({id: 'b', defaultMessage: 'No'})})",
            &options
        )
        .as_deref(),
        Some("$t({id: \"a\", defaultMessage: [{\"type\":0,\"value\":\"Hi\"}]})")
    );
}

#[test]
fn only_requires_a_valid_file_for_static_evaluation() {
    let options = TransformOptions::default();
    let literal = "$t({id: 'a', defaultMessage: 'Hi'}); const a;";
    assert_eq!(
        collect_messages(literal, "a.ts", &options).unwrap().len(),
        1
    );
    let error = collect_messages("$t({id: value}); const a;", "a.ts?query", &options)
        .unwrap_err()
        .to_string();
    assert_eq!(error, "Unable to parse a.ts for static evaluation");
}

#[test]
fn maps_words_replacements_and_utf16_columns() {
    let options = TransformOptions {
        source_map: true,
        ..Default::default()
    };
    // `$`, `t`, `(`, `{`, `id`, `:`, ` `, one replacement, `}`, `)`
    assert_eq!(
        mappings("$t({id: 'a'})", &options),
        "AAAA,CAAC,CAAC,CAAC,CAAC,EAAE,CAAC,CAAC,GAAG,CAAC"
    );
    // Both halves of the emoji have a segment, and lines reset the generated column.
    assert_eq!(
        mappings("'😀'\n$t({id: 'a'})", &options),
        "AAAA,CAAC,CAAC,CAAC;AACH,CAAC,CAAC,CAAC,CAAC,EAAE,CAAC,CAAC,GAAG,CAAC"
    );
}

#[test]
fn ignores_computed_identifier_callees_and_keys() {
    let options = TransformOptions::default();
    assert_eq!(
        transform(
            "obj[formatMessage]({id: 'a', defaultMessage: 'Hi'})",
            &options
        ),
        None
    );
    let expected_id = formatjs_cli::id_generator::generate_id(
        "[sha512:contenthash:base64:6]",
        Some("Hi"),
        &None,
        None,
    )
    .unwrap();
    assert_eq!(
        transform(
            "const id = 'k', description = 'd'; $t({[id]: 'a', [description]: 'desc', defaultMessage: 'Hi'})",
            &options
        )
        .as_deref(),
        Some(
            format!(
                "const id = 'k', description = 'd'; $t({{id: \"{expected_id}\", [id]: 'a', [description]: 'desc', defaultMessage: 'Hi'}})"
            )
            .as_str()
        )
    );
    assert_eq!(transform("const id = 'k'; $t({[id]: 'a'})", &options), None);
}

#[test]
fn hashes_and_removes_object_descriptions() {
    let options = TransformOptions::default();
    assert_eq!(
        transform(
            "defineMessage({defaultMessage: 'Save', description: {text: 'Button in the editor', maxLength: 10}})",
            &options
        )
        .as_deref(),
        Some("defineMessage({id: \"f3NL2C\", defaultMessage: 'Save',})")
    );
    assert_eq!(
        transform(
            "<FormattedMessage defaultMessage=\"Save\" description={{'quoted key': {nested: [1, -2.5, true, null, 'x']}, empty: {}}} />",
            &options
        )
        .as_deref(),
        Some("<FormattedMessage id=\"qOAgMs\" defaultMessage=\"Save\" />")
    );
}
