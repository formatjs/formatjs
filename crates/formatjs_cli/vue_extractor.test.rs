use formatjs_cli::extract::{ExtractSourceInput, extract_sources, extract_to_string};
use serde_json::json;
use std::fs;

const COMP_VUE: &str = r#"<template>
  <p>
    {{
      $formatMessage({
        defaultMessage: 'in template',
        description: 'in template desc',
      })
    }}
  </p>
</template>

<script>
intl.formatMessage({
  defaultMessage: 'in script',
  description: 'in script desc',
})
</script>
"#;

const BIND_VUE: &str = r#"<template>
  <p>
    Hello!

    <button
      target="_blank"
      :title="
        $formatMessage({
          description: 'delete button title',
          defaultMessage: 'Send the item to the trash.',
        })
      "
      :class="{
        toggled: toggle,
      }"
      @click="
        alert(
          $formatMessage({
            description: 'delete result message',
            defaultMessage: 'The item has been deleted.',
          })
        )
      "
    >
      {{
        $formatMessage({
          description: 'delete button text',
          defaultMessage: 'Delete',
        })
      }}
    </button>
  </p>
</template>

<script lang="ts">
import {defineComponent} from 'vue'
export default defineComponent({
  name: 'App',

  setup() {
    const toggle = true

    return {toggle, alert: (text: any) => alert(text)}
  },
})
</script>
"#;

#[test]
fn test_vue_extractor_comp_fixture() {
    let result = extract_sources(
        &[ExtractSourceInput {
            filename: "comp.vue".into(),
            source: COMP_VUE.into(),
        }],
        Some("[contenthash:5]"),
        false,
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
    assert_eq!(messages[0].id.as_deref(), Some("f6d14"));
    assert_eq!(messages[0].default_message.as_deref(), Some("in template"));
    assert_eq!(messages[0].description, Some(json!("in template desc")));

    assert_eq!(messages[1].id.as_deref(), Some("1ebd4"));
    assert_eq!(messages[1].default_message.as_deref(), Some("in script"));
    assert_eq!(messages[1].description, Some(json!("in script desc")));
}

#[test]
fn test_vue_extractor_bind_fixture() {
    let result = extract_sources(
        &[ExtractSourceInput {
            filename: "bind.vue".into(),
            source: BIND_VUE.into(),
        }],
        Some("[contenthash:5]"),
        false,
        &[],
        &[],
        true,
        None,
        false,
        false,
    )
    .unwrap();

    let messages = &result.files[0].messages;
    assert_eq!(messages.len(), 3);

    assert_eq!(messages[0].id.as_deref(), Some("0705a"));
    assert_eq!(messages[0].default_message.as_deref(), Some("Delete"));
    assert_eq!(messages[0].description, Some(json!("delete button text")));

    assert_eq!(messages[1].id.as_deref(), Some("5b09c"));
    assert_eq!(
        messages[1].default_message.as_deref(),
        Some("Send the item to the trash.")
    );
    assert_eq!(messages[1].description, Some(json!("delete button title")));

    assert_eq!(messages[2].id.as_deref(), Some("8fba7"));
    assert_eq!(
        messages[2].default_message.as_deref(),
        Some("The item has been deleted.")
    );
    assert_eq!(
        messages[2].description,
        Some(json!("delete result message"))
    );
}

#[test]
fn test_vue_script_setup_ts_generics_and_nested_templates() {
    let source = r#"<template>
  <div>
    <template v-if="show">
      <span v-text="$formatMessage({ id: 'nested.tpl', defaultMessage: 'Nested template' })" />
    </template>
    <p v-for="(item, idx) of getItems($formatMessage({ id: 'vfor.msg', defaultMessage: 'From v-for' }))">
      {{ item }}
    </p>
    <!-- {{ $formatMessage({ id: 'commented', defaultMessage: 'Ignored' }) }} -->
  </div>
</template>

<script lang="ts">
export const identity = <T>(val: T): T => val
const fromRegular = intl.formatMessage({ id: 'regular.script', defaultMessage: 'Regular script' })
</script>

<script setup lang="ts">
const title = ref<string>(intl.formatMessage({ id: 'setup.script', defaultMessage: 'Setup script' }))
</script>

<style scoped>
/* $formatMessage({ id: 'style.ignored', defaultMessage: 'Ignored' }) */
.foo { color: red; }
</style>
"#;

    let result = extract_sources(
        &[ExtractSourceInput {
            filename: "setup.vue".into(),
            source: source.into(),
        }],
        Some("[contenthash:5]"),
        false,
        &[],
        &[],
        true,
        None,
        false,
        false,
    )
    .unwrap();

    let ids: Vec<_> = result.files[0]
        .messages
        .iter()
        .filter_map(|m| m.id.as_deref())
        .collect();
    assert_eq!(
        ids,
        vec!["nested.tpl", "vfor.msg", "regular.script", "setup.script"]
    );
}

#[test]
fn test_vue_script_with_unpaired_quotes() {
    let source = r#"<script lang="tsx">
export const Hint = () => <p>Don't {intl.formatMessage({ id: 'regular.script', defaultMessage: 'Regular script' })}</p>
</script>

<script setup>
const removeQuotes = text => text.replace(/'/g, '').replace(/`/g, '')
const title = intl.formatMessage({ id: 'setup.script', defaultMessage: 'Setup script' })
</script>

<template>
  <p>Don't {{ $formatMessage({ id: 'markup', defaultMessage: 'Markup' }) }}</p>
</template>
"#;

    let result = extract_sources(
        &[ExtractSourceInput {
            filename: "quotes.vue".into(),
            source: source.into(),
        }],
        Some("[contenthash:5]"),
        false,
        &[],
        &[],
        true,
        None,
        false,
        true,
    )
    .unwrap();

    let ids: Vec<_> = result.files[0]
        .messages
        .iter()
        .filter_map(|m| m.id.as_deref())
        .collect();
    assert_eq!(ids, vec!["markup", "regular.script", "setup.script"]);
}

#[test]
fn test_vue_source_locations_multiline() {
    let result = extract_sources(
        &[ExtractSourceInput {
            filename: "comp.vue".into(),
            source: COMP_VUE.into(),
        }],
        Some("[contenthash:5]"),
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

    let tpl_start = messages[0].start.unwrap() as usize;
    let tpl_end = messages[0].end.unwrap() as usize;
    assert!(COMP_VUE[tpl_start..tpl_end].starts_with("$formatMessage("));
    assert!(COMP_VUE[tpl_start..tpl_end].contains("'in template'"));

    let script_start = messages[1].start.unwrap() as usize;
    let script_end = messages[1].end.unwrap() as usize;
    assert!(COMP_VUE[script_start..script_end].starts_with("intl.formatMessage("));
    assert!(COMP_VUE[script_start..script_end].contains("'in script'"));
}

#[test]
fn test_vue_extract_to_string_cli_path() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("comp.vue");
    fs::write(&path, COMP_VUE).unwrap();

    let output = extract_to_string(
        &[path],
        None,
        None,
        "[contenthash:5]",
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
    assert_eq!(parsed["f6d14"]["defaultMessage"], "in template");
    assert_eq!(parsed["1ebd4"]["defaultMessage"], "in script");
}
