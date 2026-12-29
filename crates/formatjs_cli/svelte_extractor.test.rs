use formatjs_cli::extract::{ExtractSourceInput, extract_sources, extract_to_string};
use serde_json::json;
use std::fs;

const COMP_SVELTE: &str = r#"<p>
  {intl.formatMessage({
    defaultMessage: 'in template',
    description: 'in template desc',
  })}
</p>

<script>
intl.formatMessage({
  defaultMessage: 'in script',
  description: 'in script desc',
})
</script>
"#;

const BIND_SVELTE: &str = r#"<p>
  Hello!

  <button
    target="_blank"
    title={$formatMessage({
      description: 'delete button title',
      defaultMessage: 'Send the item to the trash.',
    })}
    class:toggled={toggle}
    onclick={
      () => alert(
        $formatMessage({
          description: 'delete result message',
          defaultMessage: 'The item has been deleted.',
        })
      )
    }
  >
    {$formatMessage({
      description: 'delete button text',
      defaultMessage: 'Delete',
    })}
  </button>
</p>

<script lang="ts">
  let toggle = true
</script>
"#;

#[test]
fn test_svelte_extractor_comp_fixture() {
    let result = extract_sources(
        &[ExtractSourceInput {
            filename: "comp.svelte".into(),
            source: COMP_SVELTE.into(),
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
fn test_svelte_extractor_bind_fixture() {
    let result = extract_sources(
        &[ExtractSourceInput {
            filename: "bind.svelte".into(),
            source: BIND_SVELTE.into(),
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

    assert_eq!(messages[0].id.as_deref(), Some("5b09c"));
    assert_eq!(
        messages[0].default_message.as_deref(),
        Some("Send the item to the trash.")
    );
    assert_eq!(messages[0].description, Some(json!("delete button title")));

    assert_eq!(messages[1].id.as_deref(), Some("8fba7"));
    assert_eq!(
        messages[1].default_message.as_deref(),
        Some("The item has been deleted.")
    );
    assert_eq!(
        messages[1].description,
        Some(json!("delete result message"))
    );

    assert_eq!(messages[2].id.as_deref(), Some("0705a"));
    assert_eq!(messages[2].default_message.as_deref(), Some("Delete"));
    assert_eq!(messages[2].description, Some(json!("delete button text")));
}

#[test]
fn test_svelte_formatted_message_components() {
    let source = r#"
<script lang="ts">
  import FormattedMessage from './FormattedMessage.svelte'
  import CustomMessage from './CustomMessage.svelte'
</script>

<div class="Example">
  <FormattedMessage
    id="abc"
    defaultMessage="Abcdefghi"
    description="The beginning of the alphabet"
  />
  <CustomMessage
    defaultMessage="Custom Svelte message"
    description={{source: 'custom'}}
  />
  <IgnoredMessage
    defaultMessage="Ignored Svelte message"
    description="This should not be extracted"
  />
</div>
"#;

    let result = extract_sources(
        &[ExtractSourceInput {
            filename: "formatted-message.svelte".into(),
            source: source.into(),
        }],
        Some("[contenthash:5]"),
        false,
        &["CustomMessage".into()],
        &[],
        true,
        None,
        false,
        false,
    )
    .unwrap();

    let messages = &result.files[0].messages;
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].id.as_deref(), Some("abc"));
    assert_eq!(messages[0].default_message.as_deref(), Some("Abcdefghi"));
    assert_eq!(
        messages[0].description,
        Some(json!("The beginning of the alphabet"))
    );

    assert_eq!(
        messages[1].default_message.as_deref(),
        Some("Custom Svelte message")
    );
    assert_eq!(messages[1].description, Some(json!({"source": "custom"})));
}

#[test]
fn test_svelte_control_flow_const_and_module_script() {
    let source = r#"<script module lang="ts">
  const idFn = <T>(x: T): T => x
  const modMsg = intl.formatMessage({ id: 'mod.msg', defaultMessage: 'Module script' })
</script>

<script lang="ts">
  const instMsg = intl.formatMessage({ id: 'inst.msg', defaultMessage: 'Instance script' })
</script>

{#if check(intl.formatMessage({ id: 'if.msg', defaultMessage: 'In if' }))}
  {@const label = intl.formatMessage({ id: 'const.msg', defaultMessage: 'In const' })}
  {@html intl.formatMessage({ id: 'html.msg', defaultMessage: 'In html' })}
{:else if other(intl.formatMessage({ id: 'elseif.msg', defaultMessage: 'In else if' }))}
  {#each getItems(intl.formatMessage({ id: 'each.msg', defaultMessage: 'In each' })) as item (item.id)}
    <span title="prefix {intl.formatMessage({ id: 'interp.attr', defaultMessage: 'In attr' })}">
      {item}
    </span>
  {/each}
{/if}

<style>
  /* intl.formatMessage({ id: 'style.ignored', defaultMessage: 'Ignored' }) */
  span { color: blue; }
</style>
"#;

    let result = extract_sources(
        &[ExtractSourceInput {
            filename: "control.svelte".into(),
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
        vec![
            "if.msg",
            "const.msg",
            "html.msg",
            "elseif.msg",
            "each.msg",
            "interp.attr",
            "inst.msg",
            "mod.msg",
        ]
    );
}

#[test]
fn test_svelte_script_with_unpaired_quotes() {
    let source = r#"<script module>
  const removeQuotes = text => text.replace(/'/g, '')
  const modMsg = intl.formatMessage({ id: 'mod.msg', defaultMessage: 'Module script' })
</script>

<script>
  const removeBackticks = text => text.replace(/`/g, '')
  const instMsg = intl.formatMessage({ id: 'inst.msg', defaultMessage: 'Instance script' })
</script>

<p>Don't {intl.formatMessage({ id: 'markup', defaultMessage: 'Markup' })}</p>
"#;

    let result = extract_sources(
        &[ExtractSourceInput {
            filename: "quotes.svelte".into(),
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
    assert_eq!(ids, vec!["markup", "inst.msg", "mod.msg"]);
}

#[test]
fn test_svelte_source_locations_multiline() {
    let result = extract_sources(
        &[ExtractSourceInput {
            filename: "comp.svelte".into(),
            source: COMP_SVELTE.into(),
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
    assert!(COMP_SVELTE[tpl_start..tpl_end].starts_with("intl.formatMessage("));
    assert!(COMP_SVELTE[tpl_start..tpl_end].contains("'in template'"));

    let script_start = messages[1].start.unwrap() as usize;
    let script_end = messages[1].end.unwrap() as usize;
    assert!(COMP_SVELTE[script_start..script_end].starts_with("intl.formatMessage("));
    assert!(COMP_SVELTE[script_start..script_end].contains("'in script'"));
}

#[test]
fn test_svelte_extract_to_string_cli_path() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("comp.svelte");
    fs::write(&path, COMP_SVELTE).unwrap();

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
