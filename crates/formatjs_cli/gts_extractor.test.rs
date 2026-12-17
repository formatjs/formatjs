use formatjs_cli::extract::{ExtractSourceInput, extract_sources, extract_to_string};
use serde_json::json;
use std::fs;

const COMP_GTS: &str = r#"import formatMessage from 'ember-intl/helpers/format-message';
import or from 'ember-truth-helpers/helpers/or';
import Component from '@glimmer/component';
import {service} from '@ember/service';

/*
 * We don't want to support ids passed to formatMessage in templates,
 * because the accidental risk of collision is too high.
 *
 * They are supported in JS because it's an API that we don't control.
 */
const Header = <template>
  <header>{{formatMessage 'hello from a secondary component in the same file'}}</header>
</template>;


interface Signature {
   Element: HTMLElement; 
}

export default class Comp extends Component<Signature> {
  @service intl;

  get message() {
      return this.intl.formatMessage({
          defaultMessage: 'js getter with an id',
          id: 'getter-message',
      });
  }

  get message2() {
      return this.intl.formatMessage({
          defaultMessage: 'js getter with no id',
      });
  }

  <template>
      <Header />
      <p ...attributes>
        {{formatMessage 'in template' 'in template desc'}}
      </p>

      <p>
        {{formatMessage
          '{connectorName, select,
              none {Install Service}
              other {Install {connectorName}}
          }'
          name=(or this.name 'none')
        }}
      </p>

      <!-- prettier-ignore -->
      <p>
        {{formatMessage
          '{connectorName, select,
                  none {Install Service}
                  other {Install {connectorName}}
          }'
          name=(or this.name 'none')
       }}
      </p>

      <p>
        {{formatMessage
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
          {{formatMessage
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
      </div>
  </template>
}
"#;

const COMP_GJS: &str = r#"import formatMessage from 'ember-intl/helpers/format-message';
import or from 'ember-truth-helpers/helpers/or';
import Component from '@glimmer/component';
import {service} from '@ember/service';

/*
 * We don't want to support ids passed to formatMessage in templates,
 * because the accidental risk of collision is too high.
 *
 * They are supported in JS because it's an API that we don't control.
 */
const Header = <template>
  <header>{{formatMessage "G'day!, from a secondary component in the same GJS file"}}</header>
</template>;

export default class Comp extends Component {
  @service intl;

  get message() {
      return this.intl.formatMessage({
          defaultMessage: 'js getter with an id',
          id: 'getter-message',
      });
  }

  get message2() {
      return this.intl.formatMessage({
          defaultMessage: 'js getter with no id',
      });
  }

  <template>
      <Header />
      <p>
        {{formatMessage 'in template' 'in template desc'}}
      </p>

      <p>
        {{formatMessage
          '{connectorName, select,
              none {Install Service}
              other {Install {connectorName}}
          }'
          name=(or this.name 'none')
        }}
      </p>

      <!-- prettier-ignore -->
      <p>
        {{formatMessage
          '{connectorName, select,
                  none {Install Service}
                  other {Install {connectorName}}
          }'
          name=(or this.name 'none')
       }}
      </p>

      <p>
        {{formatMessage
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
          {{formatMessage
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
      </div>
  </template>
}
"#;

#[test]
fn test_gts_extractor_gts_fixture() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("comp.gts");
    fs::write(&path, COMP_GTS).unwrap();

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
            "getter-message": {
                "defaultMessage": "js getter with an id",
            },
            "hdXT/o": {
                "defaultMessage": "js getter with no id",
            },
            "lMXYqa": {
                "defaultMessage": "{connectorName, select, none {Install Service} other {Install {connectorName}} }",
            },
            "mkhWoT": {
                "defaultMessage": "Very long message with multiple'' breaklines and multiple spaces '<a href={href}>' Link '</a>'",
                "description": "Nice description",
            },
            "o1wtct": {
                "defaultMessage": "hello from a secondary component in the same file",
            },
        })
    );
}

#[test]
fn test_gts_extractor_gjs_fixture() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("comp.gjs");
    fs::write(&path, COMP_GJS).unwrap();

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
            "FmytR9": {
                "defaultMessage": "G'day!, from a secondary component in the same GJS file",
            },
            "getter-message": {
                "defaultMessage": "js getter with an id",
            },
            "hdXT/o": {
                "defaultMessage": "js getter with no id",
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
fn test_gts_ignores_template_tags_in_strings_and_comments_and_preserves_offsets() {
    let source = r#"
const fake1 = '<template>{{formatMessage "in single string"}}</template>';
const fake2 = "<template>{{formatMessage 'in double string'}}</template>";
const fake3 = `<template>{{formatMessage 'in template literal'}}</template>`;
// <template>{{formatMessage 'in line comment'}}</template>
/* <template>{{formatMessage 'in block comment'}}</template> */

const Real = <template>
  <div>
    {{formatMessage 'real template msg' 'real desc'}}
  </div>
</template>;

const afterTemplate = intl.formatMessage({
  id: 'after.template',
  defaultMessage: 'After template',
});
"#;

    let result = extract_sources(
        &[ExtractSourceInput {
            filename: "edge.gts".into(),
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
    assert_eq!(messages.len(), 2);

    // Script message comes first with exact preserved byte offset after the multiline <template>
    assert_eq!(messages[0].id.as_deref(), Some("after.template"));
    assert_eq!(
        messages[0].default_message.as_deref(),
        Some("After template")
    );
    let js_start = messages[0].start.unwrap() as usize;
    let js_end = messages[0].end.unwrap() as usize;
    assert!(source[js_start..js_end].starts_with("intl.formatMessage("));

    // Real template message comes second with exact byte offset inside <template>
    assert_eq!(
        messages[1].default_message.as_deref(),
        Some("real template msg")
    );
    assert_eq!(messages[1].description, Some(json!("real desc")));
    let tpl_start = messages[1].start.unwrap() as usize;
    let tpl_end = messages[1].end.unwrap() as usize;
    assert!(source[tpl_start..tpl_end].starts_with("{{formatMessage"));
}
