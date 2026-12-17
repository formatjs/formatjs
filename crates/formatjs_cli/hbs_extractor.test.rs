use formatjs_cli::extract::{ExtractSourceInput, extract_sources, extract_to_string};
use serde_json::json;
use std::fs;

const COMP_HBS: &str = r#"<p>
  {{format-message 'in template' 'in template desc'}}
</p>

<p>
  {{format-message
    '{connectorName, select,
        none {Install Service}
        other {Install {connectorName}}
      }'
    name=(or this.name 'none')
  }}
</p>

<!-- prettier-ignore -->
<p>
  {{format-message
    '{connectorName, select,
				none {Install Service}
				other {Install {connectorName}}
		}'
    name=(or this.name 'none')
  }}
</p>

<p>
  {{format-message
    "Very long message with
      multiple'' breaklines
      and multiple spaces
      '<a href={href}>' Link '</a>'"
    'Nice description'
    href='/whatever/link'
    htmlSafe=true
  }}
</p>

<!-- this is the same as above but is nested so it contains more whitespaces -->
<div>
  <p>
    {{format-message
      "Very long message with
        multiple'' breaklines
        and multiple spaces
        '<a href={href}>' Link '</a>'"
      'Nice
        description'
      href='/whatever/link'
      htmlSafe=true
    }}
  </p>
</div>"#;

#[test]
fn test_hbs_extractor_comp_fixture() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("comp.hbs");
    fs::write(&path, COMP_HBS).unwrap();

    let output = extract_to_string(
        &[path],
        None,
        None,
        "[sha512:contenthash:base64:6]",
        false,
        &[],
        &[],
        &[],
        true,
        None,
        false,
        false,
        true,
    )
    .unwrap();

    let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
    assert_eq!(
        parsed,
        json!({
            "7MCO2v": {
                "defaultMessage": "in template",
                "description": "in template desc",
            },
            "lMXYqa": {
                "defaultMessage": "{connectorName, select, none {Install Service} other {Install {connectorName}} }",
            },
            "mkhWoT": {
                "defaultMessage": "Very long message with multiple'' breaklines and multiple spaces '<a href={href}>' Link '</a>'",
                "description": "Nice description",
            },
        })
    );
}

#[test]
fn test_hbs_nested_subexpressions_comments_and_escapes() {
    let source = r#"
{{! {{format-message 'ignored inline comment'}} }}
{{!-- {{format-message 'ignored block comment with }} inside'}} --}}
<!-- {{format-message 'ignored html comment'}} -->
\{{format-message 'ignored escaped mustache'}}

{{~format-message 'tilde msg' 'tilde desc'~}}
{{{formatMessage "escaped \"quote\" \\ slash"}}}
{{my-helper (format-message 'positional subexpr' 'sub desc') title=(formatMessage 'hash subexpr')}}
{{#if (format-message 'block subexpr')}}
  {{format-message dynamicVar}}
{{/if}}
"#;

    let result = extract_sources(
        &[ExtractSourceInput {
            filename: "nested.hbs".into(),
            source: source.into(),
        }],
        Some("[sha512:contenthash:base64:6]"),
        true,
        &[],
        &[],
        true,
        None,
        false,
        false,
    )
    .unwrap();

    let messages = &result.files[0].messages;
    let texts: Vec<_> = messages
        .iter()
        .filter_map(|m| m.default_message.as_deref())
        .collect();
    assert_eq!(
        texts,
        vec![
            "tilde msg",
            "escaped \"quote\" \\ slash",
            "positional subexpr",
            "hash subexpr",
            "block subexpr",
        ]
    );
    assert_eq!(messages[0].description, Some(json!("tilde desc")));
    assert_eq!(messages[2].description, Some(json!("sub desc")));

    // Verify source locations point into the original source
    for msg in messages {
        let start = msg.start.unwrap() as usize;
        let end = msg.end.unwrap() as usize;
        let slice = &source[start..end];
        assert!(
            slice.starts_with("{{") || slice.starts_with('('),
            "unexpected slice: {slice}"
        );
    }
}
