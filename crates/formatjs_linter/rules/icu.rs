use crate::config::{BlocklistElementItem, LintConfig};
use crate::diagnostic::LintDiagnostic;
use crate::rules::{LintContext, walk_icu_elements};
use crate::type_context::CountPlaceholderTypeKind;
use crate::util::{MessageDescriptorNodeInfo, ValuesInfo, patch_message_fix};
use formatjs_icu_messageformat_parser::types::{
    NumberElement, NumberSkeletonOrStyle, PluralType, ValidPluralRule,
};
use formatjs_icu_messageformat_parser::{
    LiteralElement, MessageFormatElement, Parser as IcuParser, ParserOptions,
};
use once_cell::sync::Lazy;
use oxc_span::Span;
use regex::Regex;

static MULTI_WHITESPACE_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\s{2,}").expect("valid multi-whitespace regex"));

pub fn report_invalid_icu(ctx: &mut LintContext<'_>, span: Span, error: &str) {
    let sev = ctx.config.rules.no_invalid_icu.severity;
    if !sev.is_enabled() {
        return;
    }
    ctx.report(LintDiagnostic::new(
        "no-invalid-icu",
        sev,
        format!("Failed to parse message string {error}"),
        span,
    ));
}

pub fn check_icu_rules(
    ctx: &mut LintContext<'_>,
    info: &MessageDescriptorNodeInfo,
    ast: &[MessageFormatElement],
    target_span: Span,
) {
    // 1. no-invalid-icu (check missing `other` clause since default parser options may allow it)
    if ctx.config.rules.no_invalid_icu.severity.is_enabled() && has_missing_other_clause(ast) {
        ctx.report(LintDiagnostic::new(
            "no-invalid-icu",
            ctx.config.rules.no_invalid_icu.severity,
            "Failed to parse message string MISSING_OTHER_CLAUSE",
            target_span,
        ));
    }

    // 2. no-offset
    if ctx.config.rules.no_offset.severity.is_enabled() {
        check_no_offset(ctx, ast, target_span);
    }

    // 3. no-multiple-plurals
    if ctx.config.rules.no_multiple_plurals.severity.is_enabled() {
        check_no_multiple_plurals(ctx, ast, target_span);
    }

    // 4. no-multiple-whitespaces (with autofix)
    if ctx
        .config
        .rules
        .no_multiple_whitespaces
        .severity
        .is_enabled()
    {
        check_no_multiple_whitespaces(ctx, info, ast, target_span);
    }

    // 5. no-complex-selectors
    if ctx.config.rules.no_complex_selectors.severity.is_enabled() {
        check_no_complex_selectors(ctx, ast, target_span);
    }

    // 6. no-camel-case
    if ctx.config.rules.no_camel_case.severity.is_enabled() {
        check_no_camel_case(ctx, ast, target_span);
    }

    // 7. no-emoji
    if ctx.config.rules.no_emoji.severity.is_enabled() {
        if let Some(default_msg) = info.message.default_message.as_deref() {
            check_no_emoji(ctx, default_msg, target_span);
        }
    }

    // 8. no-useless-message
    if ctx.config.rules.no_useless_message.severity.is_enabled() {
        check_no_useless_message(ctx, ast, target_span);
    }

    // 9. blocklist-elements
    if ctx.config.rules.blocklist_elements.severity.is_enabled() {
        check_blocklist_elements(ctx, ast, target_span);
    }

    // 10. no-literal-number-symbol
    if ctx
        .config
        .rules
        .no_literal_number_symbol
        .severity
        .is_enabled()
    {
        check_no_literal_number_symbol(ctx, ast, target_span);
    }

    // 11. no-count-without-plural
    if ctx
        .config
        .rules
        .no_count_without_plural
        .severity
        .is_enabled()
    {
        check_no_count_without_plural(ctx, info, ast, target_span);
    }

    // 12. no-literal-template-placeholder
    if ctx
        .config
        .rules
        .no_literal_template_placeholder
        .severity
        .is_enabled()
    {
        check_no_literal_template_placeholder(ctx, info, ast, target_span);
    }

    // 13. no-plural-one-without-count
    if ctx
        .config
        .rules
        .no_plural_one_without_count
        .severity
        .is_enabled()
    {
        check_no_plural_one_without_count(ctx, ast, target_span);
    }
}

// ---------------------------------------------------------------------------
// 1. no-invalid-icu (missing `other` clause helper)
// ---------------------------------------------------------------------------

fn has_missing_other_clause(ast: &[MessageFormatElement]) -> bool {
    for el in ast {
        match el {
            MessageFormatElement::Select(s) => {
                if !s.options.contains_key("other") {
                    return true;
                }
                for opt in s.options.values() {
                    if has_missing_other_clause(&opt.value) {
                        return true;
                    }
                }
            }
            MessageFormatElement::Plural(p) => {
                if !p.options.contains_key(&ValidPluralRule::Other) {
                    return true;
                }
                for opt in p.options.values() {
                    if has_missing_other_clause(&opt.value) {
                        return true;
                    }
                }
            }
            MessageFormatElement::Tag(t) => {
                if has_missing_other_clause(&t.children) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

// ---------------------------------------------------------------------------
// 2. no-offset
// ---------------------------------------------------------------------------

fn check_no_offset(ctx: &mut LintContext<'_>, ast: &[MessageFormatElement], target_span: Span) {
    let sev = ctx.config.rules.no_offset.severity;
    let mut offset_count = 0usize;
    walk_icu_elements(ast, &mut |el| {
        if let MessageFormatElement::Plural(p) = el
            && p.offset != 0
        {
            offset_count += 1;
        }
    });
    for _ in 0..offset_count {
        ctx.report(LintDiagnostic::new(
            "no-offset",
            sev,
            "offset is not allowed",
            target_span,
        ));
    }
}

// ---------------------------------------------------------------------------
// 3. no-multiple-plurals
// ---------------------------------------------------------------------------

fn check_no_multiple_plurals(
    ctx: &mut LintContext<'_>,
    ast: &[MessageFormatElement],
    target_span: Span,
) {
    let sev = ctx.config.rules.no_multiple_plurals.severity;
    let mut plural_count = 0usize;
    walk_icu_elements(ast, &mut |el| {
        if matches!(el, MessageFormatElement::Plural(_)) {
            plural_count += 1;
        }
    });
    for _ in 1..plural_count {
        ctx.report(LintDiagnostic::new(
            "no-multiple-plurals",
            sev,
            "Multiple plural rules in the same message",
            target_span,
        ));
    }
}

// ---------------------------------------------------------------------------
// 4. no-multiple-whitespaces (with autofix)
// ---------------------------------------------------------------------------

fn has_multiple_whitespaces(ast: &[MessageFormatElement]) -> bool {
    for el in ast {
        match el {
            MessageFormatElement::Literal(lit) => {
                if MULTI_WHITESPACE_RE.is_match(&lit.value) {
                    return true;
                }
            }
            MessageFormatElement::Plural(p) => {
                for opt in p.options.values() {
                    if has_multiple_whitespaces(&opt.value) {
                        return true;
                    }
                }
            }
            MessageFormatElement::Select(s) => {
                for opt in s.options.values() {
                    if has_multiple_whitespaces(&opt.value) {
                        return true;
                    }
                }
            }
            MessageFormatElement::Tag(t) => {
                if has_multiple_whitespaces(&t.children) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

fn collect_literal_elements<'a>(
    elements: &'a [MessageFormatElement],
    out: &mut Vec<&'a LiteralElement>,
) {
    for el in elements {
        match el {
            MessageFormatElement::Literal(lit) => out.push(lit),
            MessageFormatElement::Plural(p) => {
                for opt in p.options.values() {
                    collect_literal_elements(&opt.value, out);
                }
            }
            MessageFormatElement::Select(s) => {
                for opt in s.options.values() {
                    collect_literal_elements(&opt.value, out);
                }
            }
            MessageFormatElement::Tag(t) => {
                collect_literal_elements(&t.children, out);
            }
            _ => {}
        }
    }
}

fn trim_multi_whitespaces(message: &str, config: &LintConfig) -> Option<String> {
    let parse_opts = ParserOptions {
        ignore_tag: config.settings.ignore_tag,
        capture_location: true,
        ..ParserOptions::default()
    };
    let ast_with_loc = IcuParser::new(message, parse_opts).parse().ok()?;
    let mut literals = Vec::new();
    collect_literal_elements(&ast_with_loc, &mut literals);

    // LocationDetails.offset is a Unicode scalar (char) offset; map char index -> UTF-8 byte index.
    let mut char_to_byte: Vec<usize> = message.char_indices().map(|(b, _)| b).collect();
    char_to_byte.push(message.len());

    let mut out = String::with_capacity(message.len());
    let mut current_byte = 0usize;

    for lit in literals {
        let loc = lit.location?;
        let start_byte = *char_to_byte.get(loc.start.offset)?;
        let end_byte = *char_to_byte.get(loc.end.offset)?;
        if start_byte < current_byte || start_byte > end_byte || end_byte > message.len() {
            return None;
        }
        out.push_str(&message[current_byte..start_byte]);
        let replaced = MULTI_WHITESPACE_RE.replace_all(&message[start_byte..end_byte], " ");
        out.push_str(&replaced);
        current_byte = end_byte;
    }

    out.push_str(&message[current_byte..]);
    Some(out)
}

fn check_no_multiple_whitespaces(
    ctx: &mut LintContext<'_>,
    info: &MessageDescriptorNodeInfo,
    ast: &[MessageFormatElement],
    target_span: Span,
) {
    if !has_multiple_whitespaces(ast) {
        return;
    }

    let sev = ctx.config.rules.no_multiple_whitespaces.severity;
    let mut diag = LintDiagnostic::new(
        "no-multiple-whitespaces",
        sev,
        "Multiple consecutive whitespaces are not allowed",
        target_span,
    );

    if let Some(default_msg) = info.message.default_message.as_deref()
        && let Some(prop) = &info.default_message_prop
        && let Some(trimmed) = trim_multi_whitespaces(default_msg, ctx.config)
        && let Some(fix) = patch_message_fix(ctx.source, prop, &trimmed)
    {
        diag = diag.with_fix(fix);
    }

    ctx.report(diag);
}

// ---------------------------------------------------------------------------
// 5. no-complex-selectors
// ---------------------------------------------------------------------------

fn calculate_complexity(ast: &[MessageFormatElement]) -> usize {
    let mut total: usize = 1;
    for el in ast {
        let factor = match el {
            MessageFormatElement::Plural(p) => p
                .options
                .values()
                .map(|opt| calculate_complexity(&opt.value))
                .fold(0usize, |acc, v| acc.saturating_add(v)),
            MessageFormatElement::Select(s) => s
                .options
                .values()
                .map(|opt| calculate_complexity(&opt.value))
                .fold(0usize, |acc, v| acc.saturating_add(v)),
            MessageFormatElement::Tag(t) => calculate_complexity(&t.children),
            _ => 1,
        };
        total = total.saturating_mul(factor);
    }
    total
}

fn check_no_complex_selectors(
    ctx: &mut LintContext<'_>,
    ast: &[MessageFormatElement],
    target_span: Span,
) {
    let entry = &ctx.config.rules.no_complex_selectors;
    let limit = entry.options.limit;
    let complexity = calculate_complexity(ast);
    if complexity > limit {
        ctx.report(LintDiagnostic::new(
            "no-complex-selectors",
            entry.severity,
            format!("Message complexity is too high ({complexity} vs limit at {limit})"),
            target_span,
        ));
    }
}

// ---------------------------------------------------------------------------
// 6. no-camel-case
// ---------------------------------------------------------------------------

fn has_ascii_uppercase(s: &str) -> bool {
    s.bytes().any(|b| b.is_ascii_uppercase())
}

fn check_no_camel_case(ctx: &mut LintContext<'_>, ast: &[MessageFormatElement], target_span: Span) {
    let sev = ctx.config.rules.no_camel_case.severity;
    let mut violations = 0usize;
    walk_icu_elements(ast, &mut |el| match el {
        MessageFormatElement::Argument(a) if has_ascii_uppercase(&a.value) => {
            violations += 1;
        }
        MessageFormatElement::Number(n) if has_ascii_uppercase(&n.value) => {
            violations += 1;
        }
        MessageFormatElement::Date(d) if has_ascii_uppercase(&d.value) => {
            violations += 1;
        }
        MessageFormatElement::Time(t) if has_ascii_uppercase(&t.value) => {
            violations += 1;
        }
        MessageFormatElement::Plural(p) if has_ascii_uppercase(&p.value) => {
            violations += 1;
        }
        MessageFormatElement::Select(s) if has_ascii_uppercase(&s.value) => {
            violations += 1;
        }
        _ => {}
    });
    for _ in 0..violations {
        ctx.report(LintDiagnostic::new(
            "no-camel-case",
            sev,
            "Camel case arguments are not allowed",
            target_span,
        ));
    }
}

// ---------------------------------------------------------------------------
// 7. no-emoji
// ---------------------------------------------------------------------------

const VALID_EMOJI_VERSIONS: &[&str] = &[
    "0.6", "0.7", "1.0", "2.0", "3.0", "4.0", "5.0", "11.0", "12.0", "13.0", "13.1", "14.0",
    "15.0", "15.1", "16.0", "17.0",
];

fn is_valid_emoji_version(version: &str) -> bool {
    VALID_EMOJI_VERSIONS.contains(&version)
}

/// Unicode Emoji_Presentation property (characters displayed as emoji by default).
fn is_emoji_presentation(c: char) -> bool {
    let cp = c as u32;
    matches!(
        cp,
        0x231A..=0x231B
            | 0x23E9..=0x23EC
            | 0x23F0
            | 0x23F3
            | 0x25FD..=0x25FE
            | 0x2614..=0x2615
            | 0x2648..=0x2653
            | 0x267F
            | 0x2693
            | 0x26A1
            | 0x26AA..=0x26AB
            | 0x26BD..=0x26BE
            | 0x26C4..=0x26C5
            | 0x26CE
            | 0x26D4
            | 0x26EA
            | 0x26F2..=0x26F3
            | 0x26F5
            | 0x26FA
            | 0x26FD
            | 0x2705
            | 0x270A..=0x270B
            | 0x2728
            | 0x274C
            | 0x274E
            | 0x2753..=0x2755
            | 0x2757
            | 0x2795..=0x2797
            | 0x27B0
            | 0x27BF
            | 0x2B1B..=0x2B1C
            | 0x2B50
            | 0x2B55
            | 0x1F004
            | 0x1F0CF
            | 0x1F18E
            | 0x1F191..=0x1F19A
            | 0x1F1E6..=0x1F1FF
            | 0x1F201
            | 0x1F21A
            | 0x1F22F
            | 0x1F232..=0x1F236
            | 0x1F238..=0x1F23A
            | 0x1F250..=0x1F251
            | 0x1F300..=0x1F320
            | 0x1F32D..=0x1F335
            | 0x1F337..=0x1F37C
            | 0x1F37E..=0x1F393
            | 0x1F3A0..=0x1F3CA
            | 0x1F3CF..=0x1F3D3
            | 0x1F3E0..=0x1F3F0
            | 0x1F3F4
            | 0x1F3F8..=0x1F43E
            | 0x1F440
            | 0x1F442..=0x1F4FC
            | 0x1F4FF..=0x1F53D
            | 0x1F54B..=0x1F54E
            | 0x1F550..=0x1F567
            | 0x1F57A
            | 0x1F595..=0x1F596
            | 0x1F5A4
            | 0x1F5FB..=0x1F64F
            | 0x1F680..=0x1F6C5
            | 0x1F6CC
            | 0x1F6D0..=0x1F6D2
            | 0x1F6D5..=0x1F6D7
            | 0x1F6DC..=0x1F6DF
            | 0x1F6EB..=0x1F6EC
            | 0x1F6F4..=0x1F6FC
            | 0x1F7E0..=0x1F7EB
            | 0x1F7F0
            | 0x1F90C..=0x1F93A
            | 0x1F93C..=0x1F945
            | 0x1F947..=0x1F9FF
            | 0x1FA70..=0x1FA7C
            | 0x1FA80..=0x1FA89
            | 0x1FA8F..=0x1FAC6
            | 0x1FACE..=0x1FADC
            | 0x1FADF..=0x1FAE9
            | 0x1FAF0..=0x1FAF8
    )
}

/// Unicode Emoji property (includes text-default emoji that become visual emoji with U+FE0F).
fn is_emoji_property(c: char) -> bool {
    if is_emoji_presentation(c) {
        return true;
    }
    let cp = c as u32;
    matches!(
        cp,
        0x0023
            | 0x002A
            | 0x0030..=0x0039
            | 0x00A9
            | 0x00AE
            | 0x203C
            | 0x2049
            | 0x2122
            | 0x2139
            | 0x2194..=0x2199
            | 0x21A9..=0x21AA
            | 0x2328
            | 0x23CF
            | 0x23ED..=0x23EF
            | 0x23F1..=0x23F2
            | 0x23F8..=0x23FA
            | 0x24C2
            | 0x25AA..=0x25AB
            | 0x25B6
            | 0x25C0
            | 0x25FB..=0x25FC
            | 0x2600..=0x2604
            | 0x260E
            | 0x2611
            | 0x2618
            | 0x261D
            | 0x2620
            | 0x2622..=0x2623
            | 0x2626
            | 0x262A
            | 0x262E..=0x262F
            | 0x2638..=0x263A
            | 0x2640
            | 0x2642
            | 0x265F..=0x2660
            | 0x2663
            | 0x2665..=0x2666
            | 0x2668
            | 0x267B
            | 0x267E
            | 0x2692
            | 0x2694..=0x2697
            | 0x2699
            | 0x269B..=0x269C
            | 0x26A0
            | 0x26A7
            | 0x26B0..=0x26B1
            | 0x26C8
            | 0x26CF
            | 0x26D1
            | 0x26D3
            | 0x26E9
            | 0x26F0..=0x26F1
            | 0x26F4
            | 0x26F7..=0x26F9
            | 0x2702
            | 0x2708..=0x2709
            | 0x270C..=0x270D
            | 0x270F
            | 0x2712
            | 0x2714
            | 0x2716
            | 0x271D
            | 0x2721
            | 0x2733..=0x2734
            | 0x2744
            | 0x2747
            | 0x2763..=0x2764
            | 0x27A1
            | 0x2934..=0x2935
            | 0x2B05..=0x2B07
            | 0x3030
            | 0x303D
            | 0x3297
            | 0x3299
            | 0x1F170..=0x1F171
            | 0x1F17E..=0x1F17F
            | 0x1F202
            | 0x1F237
            | 0x1F321
            | 0x1F324..=0x1F32C
            | 0x1F336
            | 0x1F37D
            | 0x1F396..=0x1F397
            | 0x1F399..=0x1F39B
            | 0x1F39E..=0x1F39F
            | 0x1F3CB..=0x1F3CE
            | 0x1F3D4..=0x1F3DF
            | 0x1F3F3
            | 0x1F3F5
            | 0x1F3F7
            | 0x1F43F
            | 0x1F4FD
            | 0x1F549..=0x1F54A
            | 0x1F56F..=0x1F570
            | 0x1F573..=0x1F579
            | 0x1F587
            | 0x1F58A..=0x1F58D
            | 0x1F590
            | 0x1F5A5
            | 0x1F5A8
            | 0x1F5B1..=0x1F5B2
            | 0x1F5BC
            | 0x1F5C2..=0x1F5C4
            | 0x1F5D1..=0x1F5D3
            | 0x1F5DC..=0x1F5DE
            | 0x1F5E1
            | 0x1F5E3
            | 0x1F5E8
            | 0x1F5EF
            | 0x1F5F3
            | 0x1F5FA
            | 0x1F6CB
            | 0x1F6CD..=0x1F6CF
            | 0x1F6E0..=0x1F6E5
            | 0x1F6E9
            | 0x1F6F0
            | 0x1F6F3
    )
}

fn is_regional_indicator(c: char) -> bool {
    matches!(c as u32, 0x1F1E6..=0x1F1FF)
}

fn is_skin_tone_modifier(c: char) -> bool {
    matches!(c as u32, 0x1F3FB..=0x1F3FF)
}

fn is_tag_spec_char(c: char) -> bool {
    matches!(c as u32, 0xE0020..=0xE007F)
}

/// Extract visual emoji sequences (handling skin-tone modifiers, VS16, ZWJ, flags, keycaps).
fn extract_emojis(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    let mut emojis = Vec::new();
    let mut i = 0;

    while i < len {
        let ch = chars[i];

        // Regional indicator flag pair (e.g. 🇺🇸)
        if is_regional_indicator(ch) {
            let mut seq = String::new();
            seq.push(ch);
            i += 1;
            if i < len && is_regional_indicator(chars[i]) {
                seq.push(chars[i]);
                i += 1;
            }
            emojis.push(seq);
            continue;
        }

        // Visual emoji start: either Emoji_Presentation or Emoji + U+FE0F
        let starts_emoji = is_emoji_presentation(ch)
            || (is_emoji_property(ch) && i + 1 < len && chars[i + 1] == '\u{FE0F}');

        if !starts_emoji {
            i += 1;
            continue;
        }

        let mut seq = String::new();
        seq.push(ch);
        i += 1;

        loop {
            // Consume VS16, skin tone modifiers, keycap combining mark, tag sequences
            while i < len
                && (chars[i] == '\u{FE0F}'
                    || is_skin_tone_modifier(chars[i])
                    || chars[i] == '\u{20E3}'
                    || is_tag_spec_char(chars[i]))
            {
                seq.push(chars[i]);
                i += 1;
            }

            // Consume ZWJ followed by another emoji component
            if i + 1 < len && chars[i] == '\u{200D}' && is_emoji_property(chars[i + 1]) {
                seq.push(chars[i]);
                seq.push(chars[i + 1]);
                i += 2;
                continue;
            }
            break;
        }

        emojis.push(seq);
    }

    emojis
}

/// Approximate Unicode Emoji version for the first codepoint of an emoji sequence.
/// Returns `None` for unknown codepoints (treated as older/allowed, matching `emoji-utils.ts`).
fn get_emoji_version(emoji: &str) -> Option<f32> {
    let cp = emoji.chars().next()? as u32;
    let ver = match cp {
        // Emoji 0.6 (early BMP + original Japanese carrier set)
        0x0023
        | 0x002A
        | 0x0030..=0x0039
        | 0x00A9
        | 0x00AE
        | 0x203C
        | 0x2049
        | 0x2122
        | 0x2139
        | 0x2194..=0x2199
        | 0x21A9..=0x21AA
        | 0x231A..=0x231B
        | 0x23E9..=0x23EC
        | 0x23F0
        | 0x23F3
        | 0x24C2
        | 0x25AA..=0x25AB
        | 0x25B6
        | 0x25C0
        | 0x25FB..=0x25FE
        | 0x2600..=0x2601
        | 0x260E
        | 0x2611
        | 0x2614..=0x2615
        | 0x261D
        | 0x263A
        | 0x2648..=0x2653
        | 0x2660
        | 0x2663
        | 0x2665..=0x2666
        | 0x2668
        | 0x267B
        | 0x267F
        | 0x2693
        | 0x26A0..=0x26A1
        | 0x26AA..=0x26AB
        | 0x26BD..=0x26BE
        | 0x26C4..=0x26C5
        | 0x26CE
        | 0x26D4
        | 0x26EA
        | 0x26F2..=0x26F3
        | 0x26F5
        | 0x26FA
        | 0x26FD
        | 0x2702
        | 0x2705
        | 0x2708..=0x270C
        | 0x270F
        | 0x2712
        | 0x2714
        | 0x2716
        | 0x2728
        | 0x2733..=0x2734
        | 0x2744
        | 0x2747
        | 0x274C
        | 0x274E
        | 0x2753..=0x2755
        | 0x2757
        | 0x2764
        | 0x2795..=0x2797
        | 0x27A1
        | 0x27B0
        | 0x2934..=0x2935
        | 0x2B05..=0x2B07
        | 0x2B1B..=0x2B1C
        | 0x2B50
        | 0x2B55
        | 0x3030
        | 0x303D
        | 0x3297
        | 0x3299 => 0.6,

        // Emoji 0.6 / 1.0 core Unicode 6.0-8.0 blocks
        0x1F004
        | 0x1F0CF
        | 0x1F170..=0x1F19A
        | 0x1F201..=0x1F251
        | 0x1F300..=0x1F5FF
        | 0x1F600..=0x1F64F
        | 0x1F680..=0x1F6C5
        | 0x1F6CC => 1.0,

        // Regional indicators (flags)
        0x1F1E6..=0x1F1FF => 2.0,

        // Emoji 1.0 supplemental (Unicode 8.0)
        0x1F910..=0x1F918 | 0x1F980..=0x1F984 | 0x1F9C0 => 1.0,

        // Emoji 3.0 (Unicode 9.0)
        0x1F6D0..=0x1F6D2
        | 0x1F6EB..=0x1F6EC
        | 0x1F6F4..=0x1F6F6
        | 0x1F919..=0x1F91E
        | 0x1F920..=0x1F927
        | 0x1F930
        | 0x1F933..=0x1F93A
        | 0x1F93C..=0x1F93E
        | 0x1F940..=0x1F945
        | 0x1F947..=0x1F94B
        | 0x1F950..=0x1F95E
        | 0x1F985..=0x1F991 => 3.0,

        // Emoji 5.0 (Unicode 10.0)
        0x1F6F7..=0x1F6F8
        | 0x1F91F
        | 0x1F928..=0x1F92F
        | 0x1F931..=0x1F932
        | 0x1F94C
        | 0x1F95F..=0x1F96B
        | 0x1F992..=0x1F997
        | 0x1F9D0..=0x1F9E6 => 5.0,

        // Emoji 11.0 (Unicode 11.0)
        0x1F6F9
        | 0x1F94D..=0x1F94F
        | 0x1F96C..=0x1F970
        | 0x1F973..=0x1F976
        | 0x1F97A
        | 0x1F97C..=0x1F97F
        | 0x1F998..=0x1F9A2
        | 0x1F9B0..=0x1F9B9
        | 0x1F9C1..=0x1F9C2
        | 0x1F9E7..=0x1F9FF => 11.0,

        // Emoji 12.0 (Unicode 12.0)
        0x1F6D5
        | 0x1F6FA
        | 0x1F7E0..=0x1F7EB
        | 0x1F90D..=0x1F90F
        | 0x1F93F
        | 0x1F971
        | 0x1F9A5..=0x1F9AA
        | 0x1F9AE..=0x1F9AF
        | 0x1F9BA..=0x1F9BF
        | 0x1F9C3..=0x1F9CA
        | 0x1F9CD..=0x1F9CF
        | 0x1FA70..=0x1FA73
        | 0x1FA78..=0x1FA7A
        | 0x1FA80..=0x1FA82
        | 0x1FA90..=0x1FA95 => 12.0,

        // Emoji 13.0 (Unicode 13.0)
        0x1F6D6..=0x1F6D7
        | 0x1F6FB..=0x1F6FC
        | 0x1F90C
        | 0x1F972
        | 0x1F977..=0x1F978
        | 0x1F9A3..=0x1F9A4
        | 0x1F9AB..=0x1F9AD
        | 0x1F9CB
        | 0x1FA74
        | 0x1FA83..=0x1FA86
        | 0x1FA96..=0x1FAA8
        | 0x1FAB0..=0x1FAB6
        | 0x1FAC0..=0x1FAC2
        | 0x1FAD0..=0x1FAD6 => 13.0,

        // Emoji 14.0 (Unicode 14.0)
        0x1F6DD..=0x1F6DF
        | 0x1F7F0
        | 0x1F979
        | 0x1F9CC
        | 0x1FA7B..=0x1FA7C
        | 0x1FAA9..=0x1FAAC
        | 0x1FAB7..=0x1FABA
        | 0x1FAC3..=0x1FAC5
        | 0x1FAD7..=0x1FAD9
        | 0x1FAE0..=0x1FAE7
        | 0x1FAF0..=0x1FAF6 => 14.0,

        // Emoji 15.0 (Unicode 15.0)
        0x1F6DC
        | 0x1FA75..=0x1FA77
        | 0x1FA87..=0x1FA88
        | 0x1FAAD..=0x1FAAF
        | 0x1FABB..=0x1FABD
        | 0x1FABF
        | 0x1FACE..=0x1FACF
        | 0x1FADA..=0x1FADB
        | 0x1FAE8
        | 0x1FAF7..=0x1FAF8 => 15.0,

        // Emoji 16.0 (Unicode 16.0)
        0x1FA89 | 0x1FA8F | 0x1FABE | 0x1FAC6 | 0x1FADC | 0x1FADF | 0x1FAE9 => 16.0,

        _ => return None,
    };
    Some(ver)
}

fn check_no_emoji(ctx: &mut LintContext<'_>, default_msg: &str, target_span: Span) {
    let emojis = extract_emojis(default_msg);
    if emojis.is_empty() {
        return;
    }

    let entry = &ctx.config.rules.no_emoji;
    let valid_version = entry
        .options
        .version_above
        .as_deref()
        .filter(|v| is_valid_emoji_version(v));

    if let Some(version_above) = valid_version {
        let max_ver: f32 = version_above.parse().unwrap_or(f32::MAX);
        for emoji in emojis {
            if let Some(emoji_ver) = get_emoji_version(&emoji)
                && emoji_ver > max_ver
            {
                ctx.report(LintDiagnostic::new(
                    "no-emoji",
                    entry.severity,
                    format!(
                        "Emojis above version {version_above} are not allowed - Emoji: {emoji}"
                    ),
                    target_span,
                ));
            }
        }
    } else {
        ctx.report(LintDiagnostic::new(
            "no-emoji",
            entry.severity,
            "Emojis are not allowed",
            target_span,
        ));
    }
}

// ---------------------------------------------------------------------------
// 8. no-useless-message
// ---------------------------------------------------------------------------

fn check_no_useless_message(
    ctx: &mut LintContext<'_>,
    ast: &[MessageFormatElement],
    target_span: Span,
) {
    if ast.len() != 1 {
        return;
    }
    let msg = match &ast[0] {
        MessageFormatElement::Argument(_) => "Unnecessary formatted message.",
        MessageFormatElement::Number(_) => {
            "Unnecessary formatted message: just use FormattedNumber or intl.formatNumber."
        }
        MessageFormatElement::Date(_) => {
            "Unnecessary formatted message: just use FormattedDate or intl.formatDate."
        }
        MessageFormatElement::Time(_) => {
            "Unnecessary formatted message: just use FormattedTime or intl.formatTime."
        }
        _ => return,
    };
    ctx.report(LintDiagnostic::new(
        "no-useless-message",
        ctx.config.rules.no_useless_message.severity,
        msg,
        target_span,
    ));
}

// ---------------------------------------------------------------------------
// 9. blocklist-elements
// ---------------------------------------------------------------------------

fn element_value(el: &MessageFormatElement) -> Option<&str> {
    match el {
        MessageFormatElement::Literal(e) => Some(&e.value),
        MessageFormatElement::Argument(e) => Some(&e.value),
        MessageFormatElement::Number(e) => Some(&e.value),
        MessageFormatElement::Date(e) => Some(&e.value),
        MessageFormatElement::Time(e) => Some(&e.value),
        MessageFormatElement::Select(e) => Some(&e.value),
        MessageFormatElement::Plural(e) => Some(&e.value),
        MessageFormatElement::Tag(e) => Some(&e.value),
        MessageFormatElement::Pound(_) => None,
    }
}

fn is_element_blocklisted(
    blocklist: &[BlocklistElementItem],
    element_type: &str,
    element: &MessageFormatElement,
) -> bool {
    blocklist.iter().any(|entry| match entry {
        BlocklistElementItem::Simple(s) => s == element_type,
        BlocklistElementItem::SelectAllow { kind, allow } => {
            if kind != element_type {
                return false;
            }
            if let Some(ref allowed_var) = allow.variable
                && element_value(element) != Some(allowed_var.as_str())
            {
                return true;
            }
            let Some(ref allowed_options) = allow.options else {
                return false;
            };
            match element {
                MessageFormatElement::Select(s) => {
                    s.options.len() != allowed_options.len()
                        || s.options.keys().any(|k| !allowed_options.contains(k))
                }
                MessageFormatElement::Plural(p) => {
                    p.options.len() != allowed_options.len()
                        || p.options
                            .keys()
                            .any(|k| !allowed_options.iter().any(|a| a == k.as_str()))
                }
                _ => true,
            }
        }
    })
}

fn collect_blocklist_errors(
    blocklist: &[BlocklistElementItem],
    ast: &[MessageFormatElement],
    out: &mut Vec<&'static str>,
) {
    for el in ast {
        match el {
            MessageFormatElement::Literal(_) => {
                if is_element_blocklisted(blocklist, "literal", el) {
                    out.push("literal");
                }
            }
            MessageFormatElement::Argument(_) => {
                if is_element_blocklisted(blocklist, "argument", el) {
                    out.push("argument");
                }
            }
            MessageFormatElement::Number(_) => {
                if is_element_blocklisted(blocklist, "number", el) {
                    out.push("number");
                }
            }
            MessageFormatElement::Date(_) => {
                if is_element_blocklisted(blocklist, "date", el) {
                    out.push("date");
                }
            }
            MessageFormatElement::Time(_) => {
                if is_element_blocklisted(blocklist, "time", el) {
                    out.push("time");
                }
            }
            MessageFormatElement::Select(s) => {
                if is_element_blocklisted(blocklist, "select", el) {
                    out.push("select");
                }
                for opt in s.options.values() {
                    collect_blocklist_errors(blocklist, &opt.value, out);
                }
            }
            MessageFormatElement::Plural(p) => {
                if is_element_blocklisted(blocklist, "plural", el) {
                    out.push("plural");
                }
                if p.plural_type == PluralType::Ordinal
                    && is_element_blocklisted(blocklist, "selectordinal", el)
                {
                    out.push("selectordinal");
                }
                for opt in p.options.values() {
                    collect_blocklist_errors(blocklist, &opt.value, out);
                }
            }
            MessageFormatElement::Tag(t) => {
                if is_element_blocklisted(blocklist, "tag", el) {
                    out.push("tag");
                }
                collect_blocklist_errors(blocklist, &t.children, out);
            }
            MessageFormatElement::Pound(_) => {}
        }
    }
}

fn check_blocklist_elements(
    ctx: &mut LintContext<'_>,
    ast: &[MessageFormatElement],
    target_span: Span,
) {
    let entry = &ctx.config.rules.blocklist_elements;
    if entry.options.elements.is_empty() {
        return;
    }
    let mut violations = Vec::new();
    collect_blocklist_errors(&entry.options.elements, ast, &mut violations);
    for element_type in violations {
        ctx.report(LintDiagnostic::new(
            "blocklist-elements",
            entry.severity,
            format!("{element_type} element is blocklisted"),
            target_span,
        ));
    }
}

// ---------------------------------------------------------------------------
// 10. no-literal-number-symbol
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SymbolKind {
    Percent,
    Permille,
    Sign,
    Currency,
    Degree,
}

static SUFFIX_PERCENT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[ \u{00a0}\u{202f}]?[%٪﹪％]").expect("valid percent suffix regex"));
static SUFFIX_PERMILLE_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[ \u{00a0}\u{202f}]?[‰؉]").expect("valid permille suffix regex"));
static SUFFIX_DEGREE_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[ \u{00a0}\u{202f}]?(?:°|℃|℉)").expect("valid degree suffix regex"));
static SUFFIX_CURRENCY_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[ \u{00a0}\u{202f}]?\p{Sc}").expect("valid currency suffix regex"));

static PREFIX_PERCENT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"[%٪﹪％][ \u{00a0}\u{202f}]?$").expect("valid percent prefix regex"));
static PREFIX_PERMILLE_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"[‰؉][ \u{00a0}\u{202f}]?$").expect("valid permille prefix regex"));
static PREFIX_CURRENCY_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\p{Sc}[ \u{00a0}\u{202f}]?$").expect("valid currency prefix regex"));

static SIGN_PREFIX_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(^|[\s(\[])[+\-−＋－﹢﹣]$").expect("valid sign prefix regex"));

fn satisfies_symbol_kind(element: &NumberElement, kind: SymbolKind) -> bool {
    let Some(style) = element.style.as_ref() else {
        return false;
    };
    match style {
        NumberSkeletonOrStyle::String(s) => match kind {
            SymbolKind::Percent => s == "percent",
            SymbolKind::Currency => s == "currency",
            _ => false,
        },
        NumberSkeletonOrStyle::Skeleton(skeleton) => skeleton.tokens.iter().any(|t| match kind {
            SymbolKind::Percent => matches!(t.stem.as_str(), "percent" | "%"),
            SymbolKind::Permille => t.stem == "permille",
            SymbolKind::Sign => matches!(
                t.stem.as_str(),
                "sign-always"
                    | "sign-except-zero"
                    | "sign-accounting-always"
                    | "sign-accounting-except-zero"
                    | "+!"
                    | "+?"
                    | "()!"
                    | "()?"
            ),
            SymbolKind::Currency => t.stem == "currency",
            SymbolKind::Degree => matches!(t.stem.as_str(), "unit" | "measure-unit"),
        }),
    }
}

fn literal_at(ast: &[MessageFormatElement], index: usize) -> Option<&str> {
    match ast.get(index) {
        Some(MessageFormatElement::Literal(lit)) => Some(lit.value.as_str()),
        _ => None,
    }
}

fn push_unique_kind(kinds: &mut Vec<SymbolKind>, kind: SymbolKind) {
    if !kinds.contains(&kind) {
        kinds.push(kind);
    }
}

fn symbols_next_to(ast: &[MessageFormatElement], index: usize) -> Vec<SymbolKind> {
    let mut kinds = Vec::new();
    if let Some(after) = literal_at(ast, index + 1) {
        for (kind, re) in [
            (SymbolKind::Percent, &*SUFFIX_PERCENT_RE),
            (SymbolKind::Permille, &*SUFFIX_PERMILLE_RE),
            (SymbolKind::Degree, &*SUFFIX_DEGREE_RE),
            (SymbolKind::Currency, &*SUFFIX_CURRENCY_RE),
        ] {
            if re.is_match(after) {
                push_unique_kind(&mut kinds, kind);
            }
        }
    }
    if index > 0
        && let Some(before) = literal_at(ast, index - 1)
    {
        for (kind, re) in [
            (SymbolKind::Percent, &*PREFIX_PERCENT_RE),
            (SymbolKind::Permille, &*PREFIX_PERMILLE_RE),
            (SymbolKind::Currency, &*PREFIX_CURRENCY_RE),
        ] {
            if re.is_match(before) {
                push_unique_kind(&mut kinds, kind);
            }
        }
        if let Some(caps) = SIGN_PREFIX_RE.captures(before) {
            let leading = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            if !leading.is_empty() || index - 1 == 0 {
                push_unique_kind(&mut kinds, SymbolKind::Sign);
            }
        }
    }
    kinds
}

fn collect_literal_number_symbol_errors(
    ast: &[MessageFormatElement],
    out: &mut Vec<(SymbolKind, String)>,
) {
    for (index, element) in ast.iter().enumerate() {
        match element {
            MessageFormatElement::Argument(a) => {
                for kind in symbols_next_to(ast, index) {
                    out.push((kind, a.value.clone()));
                }
            }
            MessageFormatElement::Number(n) => {
                for kind in symbols_next_to(ast, index) {
                    if satisfies_symbol_kind(n, kind) {
                        continue;
                    }
                    out.push((kind, n.value.clone()));
                }
            }
            MessageFormatElement::Plural(p) => {
                for opt in p.options.values() {
                    collect_literal_number_symbol_errors(&opt.value, out);
                }
            }
            MessageFormatElement::Select(s) => {
                for opt in s.options.values() {
                    collect_literal_number_symbol_errors(&opt.value, out);
                }
            }
            MessageFormatElement::Tag(t) => {
                collect_literal_number_symbol_errors(&t.children, out);
            }
            _ => {}
        }
    }
}

fn check_no_literal_number_symbol(
    ctx: &mut LintContext<'_>,
    ast: &[MessageFormatElement],
    target_span: Span,
) {
    let sev = ctx.config.rules.no_literal_number_symbol.severity;
    let mut errors = Vec::new();
    collect_literal_number_symbol_errors(ast, &mut errors);
    for (kind, argument) in errors {
        let message = match kind {
            SymbolKind::Percent => format!(
                "Format `{argument}` with `::percent` and pass a ratio instead of writing a literal percent sign. Locales control the symbol, spacing and position."
            ),
            SymbolKind::Permille => format!(
                "Format `{argument}` with `::permille` and pass a ratio instead of writing a literal per mille sign."
            ),
            SymbolKind::Sign => format!(
                "Format `{argument}` with `::sign-always` (or `sign-except-zero`) instead of writing a literal plus or minus sign. Locales control the sign glyph and position."
            ),
            SymbolKind::Currency => format!(
                "Format `{argument}` with `::currency/XXX` instead of writing a literal currency symbol. Locales control the symbol, spacing and position."
            ),
            SymbolKind::Degree => format!(
                "Format `{argument}` with `::unit/celsius`, `::unit/fahrenheit` or `::unit/degree` instead of writing a literal degree sign."
            ),
        };
        ctx.report(LintDiagnostic::new(
            "no-literal-number-symbol",
            sev,
            message,
            target_span,
        ));
    }
}

// ---------------------------------------------------------------------------
// 11. no-count-without-plural
// ---------------------------------------------------------------------------

static DEFAULT_COUNT_PATTERN_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"^(?:count|n|num|total|quantity|qty|\w+Count|\w+Total)$")
        .expect("valid default count pattern regex")
});

static PLURAL_NOUN_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^\s+(\p{L}*\p{Ll}s)\b").expect("valid plural noun regex"));

const NOT_NOUNS: &[&str] = &[
    "as", "has", "his", "is", "its", "plus", "this", "us", "was", "yes",
];

fn is_counted_noun(ast: &[MessageFormatElement], index: usize) -> bool {
    let next = literal_at(ast, index + 1).unwrap_or("");
    if let Some(caps) = PLURAL_NOUN_RE.captures(next)
        && let Some(noun) = caps.get(1)
    {
        return !NOT_NOUNS.contains(&noun.as_str().to_lowercase().as_str());
    }
    next == " " && matches!(ast.get(index + 2), Some(MessageFormatElement::Argument(_)))
}

fn find_count<'a>(
    ctx: &mut LintContext<'_>,
    values_span: Option<Span>,
    ast: &'a [MessageFormatElement],
    count_pattern: &Regex,
) -> Option<&'a str> {
    for (index, element) in ast.iter().enumerate() {
        match element {
            MessageFormatElement::Argument(a) => {
                if is_counted_noun(ast, index)
                    && is_count_placeholder(ctx, values_span, &a.value, count_pattern)
                {
                    return Some(&a.value);
                }
            }
            MessageFormatElement::Number(n) => {
                if is_counted_noun(ast, index)
                    && is_count_placeholder(ctx, values_span, &n.value, count_pattern)
                {
                    return Some(&n.value);
                }
            }
            MessageFormatElement::Select(s) => {
                for opt in s.options.values() {
                    if let Some(found) = find_count(ctx, values_span, &opt.value, count_pattern) {
                        return Some(found);
                    }
                }
            }
            MessageFormatElement::Tag(t) => {
                if let Some(found) = find_count(ctx, values_span, &t.children, count_pattern) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

fn is_count_placeholder(
    ctx: &mut LintContext<'_>,
    values_span: Option<Span>,
    placeholder_name: &str,
    count_pattern: &Regex,
) -> bool {
    if let (Some(v_span), Some(tc)) = (values_span, ctx.type_ctx.as_mut()) {
        match tc.classify_values_property_count_type(v_span, placeholder_name) {
            CountPlaceholderTypeKind::Numeric => return true,
            CountPlaceholderTypeKind::NonNumeric => return false,
            CountPlaceholderTypeKind::Indeterminate => {}
        }
    }
    count_pattern.is_match(placeholder_name)
}

fn check_no_count_without_plural(
    ctx: &mut LintContext<'_>,
    info: &MessageDescriptorNodeInfo,
    ast: &[MessageFormatElement],
    target_span: Span,
) {
    let entry = &ctx.config.rules.no_count_without_plural;
    let severity = entry.severity;
    let custom_re = match entry.options.count_pattern.as_deref() {
        Some(pattern) => match Regex::new(pattern) {
            Ok(re) => Some(re),
            Err(_) => return,
        },
        None => None,
    };
    let count_pattern = custom_re.as_ref().unwrap_or(&*DEFAULT_COUNT_PATTERN_RE);
    let values_span = info.values_info.as_ref().map(|v| v.span);
    if let Some(argument) = find_count(ctx, values_span, ast, count_pattern) {
        ctx.report(LintDiagnostic::new(
            "no-count-without-plural",
            severity,
            format!(
                "Put the noun after `{argument}` inside `{{{argument}, plural, one {{# …}} other {{# …}}}}`. Other locales inflect the noun for up to 6 plural categories; `{{{argument}, number}}` alone only localizes the digits."
            ),
            target_span,
        ));
    }
}

fn find_numeric_count<'a>(
    ctx: &mut LintContext<'_>,
    values_span: Span,
    ast: &'a [MessageFormatElement],
) -> Option<&'a str> {
    for (index, element) in ast.iter().enumerate() {
        match element {
            MessageFormatElement::Argument(a) => {
                if is_counted_noun(ast, index)
                    && ctx.type_ctx.as_mut().is_some_and(|tc| {
                        tc.classify_values_property_count_type(values_span, &a.value)
                            == CountPlaceholderTypeKind::Numeric
                    })
                {
                    return Some(&a.value);
                }
            }
            MessageFormatElement::Number(n) => {
                if is_counted_noun(ast, index)
                    && ctx.type_ctx.as_mut().is_some_and(|tc| {
                        tc.classify_values_property_count_type(values_span, &n.value)
                            == CountPlaceholderTypeKind::Numeric
                    })
                {
                    return Some(&n.value);
                }
            }
            MessageFormatElement::Select(s) => {
                for opt in s.options.values() {
                    if let Some(found) = find_numeric_count(ctx, values_span, &opt.value) {
                        return Some(found);
                    }
                }
            }
            MessageFormatElement::Tag(t) => {
                if let Some(found) = find_numeric_count(ctx, values_span, &t.children) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

/// Type-aware `no-count-without-plural` check at a referenced descriptor call site.
///
/// Only checks placeholders whose call-site `values` property resolves to a numeric TypeScript
/// type, avoiding duplicate regex-only diagnostics already reported at `defineMessage(s)`.
pub fn check_referenced_no_count_without_plural(
    ctx: &mut LintContext<'_>,
    values_span: Span,
    ast: &[MessageFormatElement],
    target_span: Span,
) {
    let severity = ctx.config.rules.no_count_without_plural.severity;
    if !severity.is_enabled() {
        return;
    }
    if let Some(argument) = find_numeric_count(ctx, values_span, ast) {
        ctx.report(LintDiagnostic::new(
            "no-count-without-plural",
            severity,
            format!(
                "Put the noun after `{argument}` inside `{{{argument}, plural, one {{# …}} other {{# …}}}}`. Other locales inflect the noun for up to 6 plural categories; `{{{argument}, number}}` alone only localizes the digits."
            ),
            target_span,
        ));
    }
}

// ---------------------------------------------------------------------------
// 12. no-literal-template-placeholder
// ---------------------------------------------------------------------------

static TEMPLATE_PLACEHOLDER_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"\{\{\s*[\p{L}_$][\p{L}\p{N}_$.]*\s*\}\}|%(?:%|(?:\d+\$)?(?:\([\p{L}_][\p{L}\p{N}_]*\))?[sd@])",
    )
    .expect("valid template placeholder regex")
});

fn collect_template_tokens_from_str(text: &str, tokens: &mut Vec<String>) {
    for m in TEMPLATE_PLACEHOLDER_RE.find_iter(text) {
        let token = m.as_str();
        if token != "%%" && !tokens.iter().any(|existing| existing == token) {
            tokens.push(token.to_string());
        }
    }
}

fn collect_template_tokens(ast: &[MessageFormatElement], tokens: &mut Vec<String>) {
    for element in ast {
        match element {
            MessageFormatElement::Literal(lit) => {
                collect_template_tokens_from_str(&lit.value, tokens);
            }
            MessageFormatElement::Plural(p) => {
                for opt in p.options.values() {
                    collect_template_tokens(&opt.value, tokens);
                }
            }
            MessageFormatElement::Select(s) => {
                for opt in s.options.values() {
                    collect_template_tokens(&opt.value, tokens);
                }
            }
            MessageFormatElement::Tag(t) => {
                collect_template_tokens(&t.children, tokens);
            }
            _ => {}
        }
    }
}

fn check_no_literal_template_placeholder(
    ctx: &mut LintContext<'_>,
    info: &MessageDescriptorNodeInfo,
    ast: &[MessageFormatElement],
    target_span: Span,
) {
    let sev = ctx.config.rules.no_literal_template_placeholder.severity;
    let mut tokens = Vec::new();
    collect_template_tokens(ast, &mut tokens);
    for token in tokens {
        ctx.report(LintDiagnostic::new(
            "no-literal-template-placeholder",
            sev,
            format!(
                "`{token}` is literal text in ICU, not a placeholder. Use an ICU argument like `{{name}}` and pass the value when formatting, instead of replacing the token after translation."
            ),
            target_span,
        ));
    }

    if let Some(values) = &info.values_info {
        check_values_no_literal_template_placeholder(ctx, values);
    }
}

/// Type-aware `no-literal-template-placeholder` check for call-site `values` properties
/// (inspecting string-literal-typed variables, props, enums, and constants without re-checking
/// the descriptor's `defaultMessage` itself).
pub fn check_values_no_literal_template_placeholder(
    ctx: &mut LintContext<'_>,
    values: &ValuesInfo,
) {
    let sev = ctx.config.rules.no_literal_template_placeholder.severity;
    if !sev.is_enabled() {
        return;
    }
    let Some(tc) = ctx.type_ctx.as_mut() else {
        return;
    };

    let mut value_reports: Vec<(Span, String)> = Vec::new();
    for &prop_span in &values.property_value_spans {
        let mut prop_tokens = Vec::new();
        for lit in tc.collect_string_literal_values_at_span(prop_span) {
            collect_template_tokens_from_str(&lit, &mut prop_tokens);
        }
        for token in prop_tokens {
            value_reports.push((prop_span, token));
        }
    }

    if values.static_keys.is_none() {
        let mut obj_tokens = Vec::new();
        for lit in tc.collect_object_property_string_literals(values.span) {
            collect_template_tokens_from_str(&lit, &mut obj_tokens);
        }
        for token in obj_tokens {
            if !value_reports.iter().any(|(_, existing)| existing == &token) {
                value_reports.push((values.span, token));
            }
        }
    }

    for (span, token) in value_reports {
        ctx.report(LintDiagnostic::new(
            "no-literal-template-placeholder",
            sev,
            format!(
                "`{token}` is literal text in ICU, not a placeholder. Use an ICU argument like `{{name}}` and pass the value when formatting, instead of replacing the token after translation."
            ),
            span,
        ));
    }
}

// ---------------------------------------------------------------------------
// 13. no-plural-one-without-count
// ---------------------------------------------------------------------------

fn shows_count(ast: &[MessageFormatElement], argument: &str) -> bool {
    ast.iter().any(|element| match element {
        MessageFormatElement::Pound(_) => true,
        MessageFormatElement::Argument(a) => a.value == argument,
        MessageFormatElement::Number(n) => n.value == argument,
        MessageFormatElement::Select(s) => s
            .options
            .values()
            .any(|opt| has_argument(&opt.value, argument)),
        MessageFormatElement::Plural(p) => p
            .options
            .values()
            .any(|opt| has_argument(&opt.value, argument)),
        MessageFormatElement::Tag(t) => shows_count(&t.children, argument),
        _ => false,
    })
}

fn has_argument(ast: &[MessageFormatElement], argument: &str) -> bool {
    ast.iter().any(|element| match element {
        MessageFormatElement::Argument(a) => a.value == argument,
        MessageFormatElement::Number(n) => n.value == argument,
        MessageFormatElement::Select(s) => s
            .options
            .values()
            .any(|opt| has_argument(&opt.value, argument)),
        MessageFormatElement::Plural(p) => p
            .options
            .values()
            .any(|opt| has_argument(&opt.value, argument)),
        MessageFormatElement::Tag(t) => has_argument(&t.children, argument),
        _ => false,
    })
}

fn collect_countless_one(ast: &[MessageFormatElement], found: &mut Vec<String>) {
    for element in ast {
        match element {
            MessageFormatElement::Plural(p) => {
                if let Some(one) = p.options.get(&ValidPluralRule::One)
                    && !shows_count(&one.value, &p.value)
                    && !found.iter().any(|existing| existing == &p.value)
                {
                    found.push(p.value.clone());
                }
                for opt in p.options.values() {
                    collect_countless_one(&opt.value, found);
                }
            }
            MessageFormatElement::Select(s) => {
                for opt in s.options.values() {
                    collect_countless_one(&opt.value, found);
                }
            }
            MessageFormatElement::Tag(t) => {
                collect_countless_one(&t.children, found);
            }
            _ => {}
        }
    }
}

fn check_no_plural_one_without_count(
    ctx: &mut LintContext<'_>,
    ast: &[MessageFormatElement],
    target_span: Span,
) {
    let sev = ctx.config.rules.no_plural_one_without_count.severity;
    let mut found = Vec::new();
    collect_countless_one(ast, &mut found);
    for argument in found {
        ctx.report(LintDiagnostic::new(
            "no-plural-one-without-count",
            sev,
            format!(
                "The `one` branch of `{argument}` never shows the count, but `one` also matches 21, 31… in Russian and 0 in French. Show the number with `#`, and move wording meant only for exactly one into `=1 {{…}}`."
            ),
            target_span,
        ));
    }
}

#[cfg(test)]
mod tests {
    use crate::config::{
        ALL_RULE_NAMES, BlocklistElementItem, BlocklistElementsOptions, BlocklistSelectAllow,
        LintConfig, NoComplexSelectorsOptions, NoCountWithoutPluralOptions, NoEmojiOptions,
        RuleEntry,
    };
    use crate::diagnostic::{Severity, apply_fixes};
    use crate::lint_source;
    use oxc_span::SourceType;

    fn lint(code: &str, config: &LintConfig) -> Vec<crate::LintDiagnostic> {
        lint_source(code, SourceType::tsx(), config)
    }

    // 1. no-invalid-icu
    #[test]
    fn no_invalid_icu_valid_and_invalid() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_invalid_icu = RuleEntry::error();

        let valid = r#"defineMessage({ defaultMessage: 'Hello {name}, {count, plural, one {# item} other {# items}}' })"#;
        assert!(lint(valid, &cfg).is_empty());

        // Unclosed brace
        let invalid_brace = r#"defineMessage({ defaultMessage: 'Hello {name' })"#;
        let diags = lint(invalid_brace, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "no-invalid-icu");
        assert!(diags[0].message.contains("Failed to parse message string"));

        // Missing `other` clause in plural
        let missing_other = r#"defineMessage({ defaultMessage: '{count, plural, one {# item}}' })"#;
        let diags = lint(missing_other, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "no-invalid-icu");
        assert!(diags[0].message.contains("MISSING_OTHER_CLAUSE"));

        // Missing `other` clause in select
        let missing_other_select =
            r#"defineMessage({ defaultMessage: '{gender, select, male {He}}' })"#;
        let diags = lint(missing_other_select, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "no-invalid-icu");
    }

    // 2. no-offset
    #[test]
    fn no_offset_valid_and_invalid() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_offset = RuleEntry::error();

        let valid =
            r#"defineMessage({ defaultMessage: '{count, plural, one {#} other {# more}}' })"#;
        assert!(lint(valid, &cfg).is_empty());

        let invalid = r#"defineMessage({ defaultMessage: '{count, plural, offset:1 one {#} other {# more}}' })"#;
        let diags = lint(invalid, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "no-offset");
        assert_eq!(diags[0].message, "offset is not allowed");
    }

    // 3. no-multiple-plurals
    #[test]
    fn no_multiple_plurals_valid_and_invalid() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_multiple_plurals = RuleEntry::error();

        let valid =
            r#"defineMessage({ defaultMessage: '{count, plural, one {# dog} other {# dogs}}' })"#;
        assert!(lint(valid, &cfg).is_empty());

        let invalid_sibling = r#"defineMessage({ defaultMessage: '{a, plural, one {#} other {#}} {b, plural, one {#} other {#}}' })"#;
        let diags = lint(invalid_sibling, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "no-multiple-plurals");
        assert_eq!(
            diags[0].message,
            "Multiple plural rules in the same message"
        );

        let invalid_nested = r#"defineMessage({ defaultMessage: '{a, plural, one {{b, plural, one {#} other {#}}} other {#}}' })"#;
        let diags = lint(invalid_nested, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "no-multiple-plurals");
    }

    // 4. no-multiple-whitespaces (including autofix)
    #[test]
    fn no_multiple_whitespaces_valid_invalid_and_autofix() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_multiple_whitespaces = RuleEntry::error();

        // Multi-line selector formatting without multiple spaces inside literals is valid
        let valid =
            "defineMessage({ defaultMessage: `a {\n  b, select,\n    c {d}\n    other {e}\n}` })";
        assert!(lint(valid, &cfg).is_empty());

        // Simple string literal autofix
        let src = r#"defineMessage({ defaultMessage: 'a   {placeHolder}' })"#;
        let diags = lint(src, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "no-multiple-whitespaces");
        let (fixed, count) = apply_fixes(src, &diags);
        assert_eq!(count, 1);
        assert_eq!(
            fixed,
            r#"defineMessage({ defaultMessage: "a {placeHolder}" })"#
        );

        // JSX attribute autofix
        let jsx = r#"<FormattedMessage defaultMessage="a   thing" />"#;
        let diags = lint(jsx, &cfg);
        assert_eq!(diags.len(), 1);
        let (fixed, count) = apply_fixes(jsx, &diags);
        assert_eq!(count, 1);
        assert_eq!(fixed, r#"<FormattedMessage defaultMessage="a thing" />"#);

        // Preserves selector indentation while collapsing literal whitespaces + multi-byte UTF-8
        let tpl = "defineMessage({ defaultMessage: `héllo     {a, select,\n  b {{c, plural, one {  d} other { #}}}\n  other {e}\n}` })";
        let diags = lint(tpl, &cfg);
        assert_eq!(diags.len(), 1);
        let (fixed, count) = apply_fixes(tpl, &diags);
        assert_eq!(count, 1);
        assert_eq!(
            fixed,
            "defineMessage({ defaultMessage: `héllo {a, select,\n  b {{c, plural, one { d} other { #}}}\n  other {e}\n}` })"
        );

        // Tag children
        let tag_src = "defineMessage({ defaultMessage: `<em>a  b</em>` })";
        let diags = lint(tag_src, &cfg);
        assert_eq!(diags.len(), 1);
        let (fixed, count) = apply_fixes(tag_src, &diags);
        assert_eq!(count, 1);
        assert_eq!(fixed, "defineMessage({ defaultMessage: `<em>a b</em>` })");
    }

    // 5. no-complex-selectors
    #[test]
    fn no_complex_selectors_valid_and_invalid() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_complex_selectors =
            RuleEntry::with(Severity::Error, NoComplexSelectorsOptions { limit: 3 });

        // Complexity = 2 (<= 3)
        let valid = r#"defineMessage({ defaultMessage: 'I have {count, plural, one {a dog} other {many dogs}}' })"#;
        assert!(lint(valid, &cfg).is_empty());

        // Complexity = 2 * 2 = 4 (> 3)
        let invalid = r#"defineMessage({ defaultMessage: '{a, select, x {1} other {2}} {b, select, y {3} other {4}}' })"#;
        let diags = lint(invalid, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "no-complex-selectors");
        assert_eq!(
            diags[0].message,
            "Message complexity is too high (4 vs limit at 3)"
        );
    }

    // 6. no-camel-case
    #[test]
    fn no_camel_case_valid_and_invalid() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_camel_case = RuleEntry::error();

        let valid = r#"defineMessage({ defaultMessage: 'Hello {user_name}' })"#;
        assert!(lint(valid, &cfg).is_empty());

        let invalid = r#"defineMessage({ defaultMessage: 'Hello {userName}' })"#;
        let diags = lint(invalid, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "no-camel-case");
        assert_eq!(diags[0].message, "Camel case arguments are not allowed");

        let invalid_plural =
            r#"defineMessage({ defaultMessage: '{itemCount, plural, one {#} other {#}}' })"#;
        let diags = lint(invalid_plural, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "no-camel-case");
    }

    // 7. no-emoji
    #[test]
    fn no_emoji_valid_invalid_and_version_above() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_emoji = RuleEntry::error();

        // Digits, #, *, ©, arrows should NOT be flagged
        for valid in [
            r#"defineMessage({ defaultMessage: 'Step 1 of 5' })"#,
            r#"defineMessage({ defaultMessage: 'Use #hashtag * © 2024 -> Profile' })"#,
            r#"defineMessage({ defaultMessage: 'Plain text ☺' })"#,
        ] {
            assert!(lint(valid, &cfg).is_empty(), "should be valid: {valid}");
        }

        // Standard emoji, VS16 emoji, ZWJ, flags should be flagged
        for invalid in [
            r#"defineMessage({ defaultMessage: 'a 😀' })"#,
            r#"defineMessage({ defaultMessage: 'I ❤️ this' })"#,
            r#"defineMessage({ defaultMessage: 'Sunny day ☀️' })"#,
            r#"defineMessage({ defaultMessage: 'Family 👨‍👩‍👧‍👦' })"#,
            r#"defineMessage({ defaultMessage: 'Flag 🇺🇸' })"#,
        ] {
            let diags = lint(invalid, &cfg);
            assert_eq!(diags.len(), 1, "should be invalid: {invalid}");
            assert_eq!(diags[0].rule, "no-emoji");
            assert_eq!(diags[0].message, "Emojis are not allowed");
        }

        // versionAbove: '12.0' allows v1.0 😀 and v12.0 🥱, rejects v13.0 🥲 and v14.0 🫠 and v15.0 🫏
        let mut ver_cfg = LintConfig::default();
        ver_cfg.rules.no_emoji = RuleEntry::with(
            Severity::Error,
            NoEmojiOptions {
                version_above: Some("12.0".to_string()),
            },
        );
        assert!(lint(r#"defineMessage({ defaultMessage: 'a 😀 🥱' })"#, &ver_cfg).is_empty());

        let diags = lint(r#"defineMessage({ defaultMessage: 'a 🫠' })"#, &ver_cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "no-emoji");
        assert!(diags[0].message.contains("Emojis above version 12.0"));
        assert!(diags[0].message.contains("🫠"));

        let diags = lint(r#"defineMessage({ defaultMessage: 'a 🫏' })"#, &ver_cfg);
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("🫏"));
    }

    // 8. no-useless-message
    #[test]
    fn no_useless_message_valid_and_invalid() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_useless_message = RuleEntry::error();

        let valid = r#"defineMessage({ defaultMessage: 'Hello {name}' })"#;
        assert!(lint(valid, &cfg).is_empty());

        let arg = r#"defineMessage({ defaultMessage: '{name}' })"#;
        let diags = lint(arg, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "no-useless-message");
        assert_eq!(diags[0].message, "Unnecessary formatted message.");

        let num = r#"defineMessage({ defaultMessage: '{n, number}' })"#;
        let diags = lint(num, &cfg);
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("FormattedNumber"));

        let date = r#"defineMessage({ defaultMessage: '{d, date}' })"#;
        let diags = lint(date, &cfg);
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("FormattedDate"));

        let time = r#"defineMessage({ defaultMessage: '{t, time}' })"#;
        let diags = lint(time, &cfg);
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("FormattedTime"));
    }

    // 9. blocklist-elements
    #[test]
    fn blocklist_elements_valid_and_invalid() {
        let mut cfg = LintConfig::default();
        cfg.rules.blocklist_elements = RuleEntry::with(
            Severity::Error,
            BlocklistElementsOptions {
                elements: vec![
                    BlocklistElementItem::Simple("selectordinal".to_string()),
                    BlocklistElementItem::SelectAllow {
                        kind: "select".to_string(),
                        allow: BlocklistSelectAllow {
                            variable: Some("gender".to_string()),
                            options: Some(vec![
                                "male".to_string(),
                                "female".to_string(),
                                "other".to_string(),
                            ]),
                        },
                    },
                ],
            },
        );

        // Allowed gender select & cardinal plural
        let valid_gender = r#"defineMessage({ defaultMessage: '{gender, select, female {She} male {He} other {They}}' })"#;
        assert!(lint(valid_gender, &cfg).is_empty());

        let valid_plural =
            r#"defineMessage({ defaultMessage: '{count, plural, one {#} other {# more}}' })"#;
        assert!(lint(valid_plural, &cfg).is_empty());

        // Disallowed select variable
        let bad_var = r#"defineMessage({ defaultMessage: '{status, select, male {He} female {She} other {They}}' })"#;
        let diags = lint(bad_var, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "blocklist-elements");
        assert_eq!(diags[0].message, "select element is blocklisted");

        // Disallowed select missing option
        let missing_opt =
            r#"defineMessage({ defaultMessage: '{gender, select, male {He} other {They}}' })"#;
        let diags = lint(missing_opt, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].message, "select element is blocklisted");

        // Disallowed selectordinal
        let ordinal =
            r#"defineMessage({ defaultMessage: '{count, selectordinal, one {#st} other {#th}}' })"#;
        let diags = lint(ordinal, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].message, "selectordinal element is blocklisted");

        // Nested inside tag
        let nested = r#"defineMessage({ defaultMessage: '<strong>{status, select, active {Active} other {Inactive}}</strong>' })"#;
        let diags = lint(nested, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].message, "select element is blocklisted");
    }

    // 10. no-literal-number-symbol
    #[test]
    fn no_literal_number_symbol_valid_and_invalid() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_literal_number_symbol = RuleEntry::error();

        for valid in [
            r#"defineMessage({ defaultMessage: 'Price drops {ratio, number, ::percent .##}+' })"#,
            r#"defineMessage({ defaultMessage: '{ratio, number, percent} done' })"#,
            r#"defineMessage({ defaultMessage: '{ratio, number, ::permille}' })"#,
            r#"defineMessage({ defaultMessage: 'Save 100% of your time' })"#,
            r#"defineMessage({ defaultMessage: '{amount, number, ::currency/USD .00/w sign-always} bonus credits' })"#,
            r#"defineMessage({ defaultMessage: '{delta, number, ::+! .0} today' })"#,
            r#"defineMessage({ defaultMessage: '{price, number, currency}/mo' })"#,
            r#"defineMessage({ defaultMessage: '{temp, number, ::unit/celsius}' })"#,
            r#"defineMessage({ defaultMessage: '{count, plural, one {+# more} other {+# more}}' })"#,
            r#"defineMessage({ defaultMessage: 'Pages {start}-{end}' })"#,
            r#"defineMessage({ defaultMessage: '{a} + {b} = {sum}' })"#,
            r#"defineMessage({ defaultMessage: '{count}+ sources' })"#,
            r#"defineMessage({ defaultMessage: 'Step {step} - {title}' })"#,
        ] {
            assert!(lint(valid, &cfg).is_empty(), "should be valid: {valid}");
        }

        // Percent (suffix, space+suffix, prefix, compact-short, tag, select)
        for (src, expected_substr) in [
            (
                r#"defineMessage({ defaultMessage: 'Price drops {ratio}%+' })"#,
                "::percent",
            ),
            (
                r#"defineMessage({ defaultMessage: 'target {weight, number} %' })"#,
                "::percent",
            ),
            (
                r#"defineMessage({ defaultMessage: 'Yüzde %{value}' })"#,
                "::percent",
            ),
            (
                r#"defineMessage({ defaultMessage: '{ratio, number, ::compact-short}%' })"#,
                "::percent",
            ),
            (
                r#"defineMessage({ defaultMessage: '<b>{value}%</b> done' })"#,
                "::percent",
            ),
            (
                r#"defineMessage({ defaultMessage: '{up, select, true {Up {delta}٪} other {Down}}' })"#,
                "::percent",
            ),
            (
                r#"defineMessage({ defaultMessage: '{rate}‰ of requests' })"#,
                "::permille",
            ),
            (
                r#"defineMessage({ defaultMessage: '+{amount} bonus credits' })"#,
                "::sign-always",
            ),
            (
                r#"defineMessage({ defaultMessage: 'Change: −{delta, number}' })"#,
                "::sign-always",
            ),
            (
                r#"defineMessage({ defaultMessage: '-{discount} off' })"#,
                "::sign-always",
            ),
            (
                r#"defineMessage({ defaultMessage: '({delta, number, ::percent} vs. -{prev})' })"#,
                "::sign-always",
            ),
            (
                r#"defineMessage({ defaultMessage: '${price}/mo' })"#,
                "::currency/XXX",
            ),
            (
                r#"defineMessage({ defaultMessage: '{price} €' })"#,
                "::currency/XXX",
            ),
            (
                r#"defineMessage({ defaultMessage: '{price, number, ::percent}¥' })"#,
                "::currency/XXX",
            ),
            (
                r#"defineMessage({ defaultMessage: '{temp}°C outside' })"#,
                "::unit/celsius",
            ),
            (
                r#"defineMessage({ defaultMessage: '{angle, number}°' })"#,
                "::unit/celsius",
            ),
            (
                r#"<FormattedMessage defaultMessage="{percent}% read" />"#,
                "::percent",
            ),
        ] {
            let diags = lint(src, &cfg);
            assert_eq!(diags.len(), 1, "expected 1 diag for: {src}");
            assert_eq!(diags[0].rule, "no-literal-number-symbol");
            assert!(
                diags[0].message.contains(expected_substr),
                "unexpected message `{}` for `{src}`",
                diags[0].message
            );
        }

        // Both sign and percent on same argument
        let both = lint(r#"defineMessage({ defaultMessage: '+{delta}%' })"#, &cfg);
        assert_eq!(both.len(), 2);
        assert!(both.iter().any(|d| d.message.contains("::percent")));
        assert!(both.iter().any(|d| d.message.contains("::sign-always")));
    }

    // 11. no-count-without-plural
    #[test]
    fn no_count_without_plural_valid_and_invalid() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_count_without_plural = RuleEntry::error();

        for valid in [
            r#"defineMessage({ defaultMessage: '{count, plural, one {# source} other {# sources}}' })"#,
            r#"defineMessage({ defaultMessage: '{count, plural, one {{quantity} unit} other {{quantity} units}}' })"#,
            r#"defineMessage({ defaultMessage: 'Showing {visibleCount, number} of {count, plural, one {# PR} other {# PRs}}' })"#,
            r#"defineMessage({ defaultMessage: 'You get {amount} of free credits' })"#,
            r#"defineMessage({ defaultMessage: 'Open issue #{number}' })"#,
            r#"defineMessage({ defaultMessage: 'up to {maxCount, number} MB' })"#,
            r#"defineMessage({ defaultMessage: '{count} is the limit' })"#,
            r#"defineMessage({ defaultMessage: '{count, number}' })"#,
        ] {
            assert!(lint(valid, &cfg).is_empty(), "should be valid: {valid}");
        }

        for invalid in [
            r#"defineMessage({ defaultMessage: '{count} sources' })"#,
            r#"defineMessage({ defaultMessage: '{count} models selected' })"#,
            r#"defineMessage({ defaultMessage: 'You can attach up to {maxCount, number} files.' })"#,
            r#"defineMessage({ defaultMessage: 'Downloaded {succeeded} of {total} artifacts' })"#,
            r#"defineMessage({ defaultMessage: '{count, number} {label}' })"#,
            r#"defineMessage({ defaultMessage: '{kind, select, file {{fileCount} files} other {}}' })"#,
            r#"<FormattedMessage defaultMessage="View diff ({count} lines changed)" />"#,
        ] {
            let diags = lint(invalid, &cfg);
            assert_eq!(diags.len(), 1, "expected 1 diag for: {invalid}");
            assert_eq!(diags[0].rule, "no-count-without-plural");
            assert!(diags[0].message.contains("Put the noun after"));
        }

        // Custom countPattern option
        let mut custom_cfg = LintConfig::default();
        custom_cfg.rules.no_count_without_plural = RuleEntry::with(
            Severity::Error,
            NoCountWithoutPluralOptions {
                count_pattern: Some("^seats$".to_string()),
            },
        );
        assert!(
            lint(
                r#"defineMessage({ defaultMessage: '{count} sources' })"#,
                &custom_cfg
            )
            .is_empty()
        );
        let diags = lint(
            r#"defineMessage({ defaultMessage: '{seats} seats left' })"#,
            &custom_cfg,
        );
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "no-count-without-plural");
    }

    // 12. no-literal-template-placeholder
    #[test]
    fn no_literal_template_placeholder_valid_and_invalid() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_literal_template_placeholder = RuleEntry::error();

        for valid in [
            r#"defineMessage({ defaultMessage: 'Its recent {direction} to {price, number, ::currency/USD}' })"#,
            r#"defineMessage({ defaultMessage: '{others, plural, =0 {{first}} other {{first} & # more}}' })"#,
            r#"defineMessage({ defaultMessage: "Type '{' to open a block" })"#,
            r#"defineMessage({ defaultMessage: '50% off, 100%' })"#,
            r#"defineMessage({ defaultMessage: '{ratio, number, ::percent} of users' })"#,
            r#"defineMessage({ defaultMessage: 'Use %PATH% on Windows' })"#,
            r#"defineMessage({ defaultMessage: 'Escaped %%s, %%d, %%@ and %%%%s' })"#,
        ] {
            assert!(lint(valid, &cfg).is_empty(), "should be valid: {valid}");
        }

        let two_mustache = lint(
            r#"defineMessage({ defaultMessage: "Its recent '{{direction}}' to '{{event_value}}'." })"#,
            &cfg,
        );
        assert_eq!(two_mustache.len(), 2);
        assert!(two_mustache[0].message.contains("`{{direction}}`"));
        assert!(two_mustache[1].message.contains("`{{event_value}}`"));

        let printf_pair = lint(
            r#"defineMessage({ defaultMessage: 'Uploaded %s of %d files' })"#,
            &cfg,
        );
        assert_eq!(printf_pair.len(), 2);
        assert!(printf_pair[0].message.contains("`%s`"));
        assert!(printf_pair[1].message.contains("`%d`"));

        for (src, expected_token) in [
            (
                r#"defineMessage({ defaultMessage: "Hello '{{ user.name }}'" })"#,
                "{{ user.name }}",
            ),
            (
                r#"defineMessage({ defaultMessage: 'Hello %(name)s' })"#,
                "%(name)s",
            ),
            (r#"defineMessage({ defaultMessage: 'Item %1$s' })"#, "%1$s"),
            (
                r#"defineMessage({ defaultMessage: '已上传%s个文件' })"#,
                "%s",
            ),
            (r#"defineMessage({ defaultMessage: 'Ranked %dth' })"#, "%d"),
            (r#"defineMessage({ defaultMessage: '%@님' })"#, "%@"),
            (
                r#"defineMessage({ defaultMessage: 'Escaped percent then placeholder: %%%s' })"#,
                "%s",
            ),
            (
                r#"defineMessage({ defaultMessage: "{count, plural, one {# alert for '{{symbol}}'} other {# alerts for '{{symbol}}'}}" })"#,
                "{{symbol}}",
            ),
            (
                r#"defineMessage({ defaultMessage: "<b>'{{name}}'</b> joined" })"#,
                "{{name}}",
            ),
            (
                r#"<FormattedMessage defaultMessage="Hi '{{name}}'" />"#,
                "{{name}}",
            ),
        ] {
            let diags = lint(src, &cfg);
            assert_eq!(diags.len(), 1, "expected 1 diag for: {src}");
            assert_eq!(diags[0].rule, "no-literal-template-placeholder");
            assert!(
                diags[0].message.contains(expected_token),
                "expected `{expected_token}` in `{}`",
                diags[0].message
            );
        }
    }

    // 13. no-plural-one-without-count
    #[test]
    fn no_plural_one_without_count_valid_and_invalid() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_plural_one_without_count = RuleEntry::error();

        for valid in [
            r#"defineMessage({ defaultMessage: '{count, plural, =1 {Someone joined the channel} one {# member joined the channel} other {# members joined the channel}}' })"#,
            r#"defineMessage({ defaultMessage: '{count, plural, =1 {Delete file} other {Delete files}}' })"#,
            r#"defineMessage({ defaultMessage: '{count, plural, one {{count} file} other {{count} files}}' })"#,
            r#"defineMessage({ defaultMessage: '{count, plural, one {{count, number} file} other {{count, number} files}}' })"#,
            r#"defineMessage({ defaultMessage: '{count, plural, one {<b>#</b> file} other {<b>#</b> files}}' })"#,
            r#"defineMessage({ defaultMessage: '{count, plural, one {{gender, select, female {She has {count} file} other {They have {count} file}}} other {# files}}' })"#,
            r#"defineMessage({ defaultMessage: '{count, plural, one {{others, plural, =0 {{count} file} other {{count} file and # more}}} other {# files}}' })"#,
            r#"defineMessage({ defaultMessage: '{place, selectordinal, one {#st} two {#nd} few {#rd} other {#th}}' })"#,
            r#"defineMessage({ defaultMessage: '{count, plural, other {# files}}' })"#,
        ] {
            assert!(lint(valid, &cfg).is_empty(), "should be valid: {valid}");
        }

        for (src, expected_arg) in [
            (
                r#"defineMessage({ defaultMessage: '{count, plural, one {Someone joined the channel} other {# members joined the channel}}' })"#,
                "count",
            ),
            (
                r#"defineMessage({ defaultMessage: '{count, plural, one {Delete file} other {Delete files}}' })"#,
                "count",
            ),
            (
                r#"defineMessage({ defaultMessage: '{count, plural, =1 {Someone joined} one {Someone joined} other {# joined}}' })"#,
                "count",
            ),
            (
                r#"defineMessage({ defaultMessage: '{place, selectordinal, one {first} other {#th}}' })"#,
                "place",
            ),
            (
                r#"defineMessage({ defaultMessage: '{count, plural, one {{gender, select, female {She has # file} other {They have # file}}} other {# files}}' })"#,
                "count",
            ),
            (
                r#"defineMessage({ defaultMessage: '{files, plural, one {{folders, plural, one {# folder} other {# folders}}} other {# files}}' })"#,
                "files",
            ),
            (
                r#"defineMessage({ defaultMessage: '{gender, select, female {{count, plural, one {her file} other {her # files}}} other {{count, plural, one {# file} other {# files}}}}' })"#,
                "count",
            ),
            (
                r#"defineMessage({ defaultMessage: '<b>{count, plural, one {A new message} other {# new messages}}</b>' })"#,
                "count",
            ),
        ] {
            let diags = lint(src, &cfg);
            assert_eq!(diags.len(), 1, "expected 1 diag for: {src}");
            assert_eq!(diags[0].rule, "no-plural-one-without-count");
            assert!(
                diags[0]
                    .message
                    .contains(&format!("The `one` branch of `{expected_arg}`")),
                "unexpected message `{}`",
                diags[0].message
            );
        }

        let two_plurals = lint(
            r#"defineMessage({ defaultMessage: '{a, plural, one {An apple} other {# apples}} and {b, plural, one {a pear} other {# pears}}' })"#,
            &cfg,
        );
        assert_eq!(two_plurals.len(), 2);
        assert!(two_plurals[0].message.contains("`a`"));
        assert!(two_plurals[1].message.contains("`b`"));
    }

    #[test]
    fn all_rule_names_and_presets_match_eslint_plugin() {
        assert_eq!(ALL_RULE_NAMES.len(), 32);

        let rec = LintConfig::recommended();
        assert_eq!(rec.rules.no_literal_string_in_jsx.severity, Severity::Warn);
        assert_eq!(
            rec.rules.no_literal_string_in_jsx.options.props.include,
            vec![["*".to_string(), "{label,placeholder,title}".to_string()]]
        );
        assert_eq!(rec.rules.prefer_full_sentence.severity, Severity::Error);
        assert_eq!(rec.rules.no_literal_number_symbol.severity, Severity::Off);
        assert_eq!(rec.rules.no_hardcoded_currency.severity, Severity::Off);
        assert_eq!(rec.rules.no_hardcoded_locale.severity, Severity::Off);
        assert_eq!(rec.rules.no_manual_plural.severity, Severity::Off);
        assert_eq!(rec.rules.no_unlocalized_sort.severity, Severity::Off);

        let strict = LintConfig::strict();
        assert_eq!(
            strict.rules.no_literal_string_in_jsx.severity,
            Severity::Error
        );
        assert_eq!(strict.rules.prefer_full_sentence.severity, Severity::Error);
        assert_eq!(
            strict.rules.no_literal_number_symbol.severity,
            Severity::Error
        );
        assert_eq!(
            strict.rules.no_count_without_plural.severity,
            Severity::Error
        );
        assert_eq!(
            strict.rules.no_literal_template_placeholder.severity,
            Severity::Error
        );
        assert_eq!(
            strict.rules.no_plural_one_without_count.severity,
            Severity::Error
        );
        assert_eq!(strict.rules.no_hardcoded_currency.severity, Severity::Off);
        assert_eq!(strict.rules.no_hardcoded_locale.severity, Severity::Off);
        assert_eq!(strict.rules.no_manual_plural.severity, Severity::Off);
        assert_eq!(strict.rules.no_unlocalized_sort.severity, Severity::Off);

        let parsed = LintConfig::from_oxlintrc_json(
            r#"{
                "rules": {
                    "formatjs/no-literal-number-symbol": "error",
                    "formatjs/no-count-without-plural": ["warn", { "countPattern": "^items$" }],
                    "formatjs/no-literal-template-placeholder": 2,
                    "formatjs/no-plural-one-without-count": "error",
                    "formatjs/no-hardcoded-currency": "error",
                    "formatjs/no-hardcoded-locale": "warn",
                    "formatjs/no-manual-plural": "warn",
                    "formatjs/no-unlocalized-sort": "error"
                }
            }"#,
        )
        .unwrap();
        assert_eq!(
            parsed.rules.no_literal_number_symbol.severity,
            Severity::Error
        );
        assert_eq!(
            parsed.rules.no_count_without_plural.severity,
            Severity::Warn
        );
        assert_eq!(
            parsed
                .rules
                .no_count_without_plural
                .options
                .count_pattern
                .as_deref(),
            Some("^items$")
        );
        assert_eq!(
            parsed.rules.no_literal_template_placeholder.severity,
            Severity::Error
        );
        assert_eq!(
            parsed.rules.no_plural_one_without_count.severity,
            Severity::Error
        );
        assert_eq!(parsed.rules.no_hardcoded_currency.severity, Severity::Error);
        assert_eq!(parsed.rules.no_hardcoded_locale.severity, Severity::Warn);
        assert_eq!(parsed.rules.no_manual_plural.severity, Severity::Warn);
        assert_eq!(parsed.rules.no_unlocalized_sort.severity, Severity::Error);
    }
}
