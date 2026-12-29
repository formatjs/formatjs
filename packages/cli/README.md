# @formatjs/cli

We've migrated the docs to https://formatjs.github.io/docs/tooling/cli.

## Migrating from v6 to v7

`formatjs extract` now decodes HTML entities in JSX attributes, as JSX compilers
do. `defaultMessage="Fish &amp; chips"` is extracted as `Fish & chips`, so the
generated ID of such a message changes.

Extract your messages again and update the IDs in your translation catalogs. If
you use `@formatjs/ts-transformer` or `@formatjs/unplugin`, upgrade them at the
same time so that build-time and extracted IDs match.
