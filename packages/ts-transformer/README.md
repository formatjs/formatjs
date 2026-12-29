# @formatjs/ts-transformer

We've migrated the docs to https://formatjs.github.io/docs/tooling/ts-transformer.

## Migrating from v5 to v6

HTML entities in JSX attributes are now decoded, as JSX compilers do.
`defaultMessage="Fish &amp; chips"` is read as `Fish & chips`, so the generated
ID of such a message changes.

Upgrade `@formatjs/cli` at the same time, then extract your messages again and
update the IDs in your translation catalogs.
