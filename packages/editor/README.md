# Headless message editor

Install `@formatjs/editor` alongside React 19. The published package exports
headless APIs and TypeScript declarations at the root, plus optional reusable UI
at `@formatjs/editor/ui`. The styled demos remain repository-only.

The React 19 editor exposes behavior without DOM, styles, a design system, an
IntlProvider, or network requests. Consumers own catalogs, persistence, loading
states, labels, layout, and providers. The StyleX view in `demo/demo.tsx` is an
example consumer, not part of the headless entry point.

The optional `demo/design-system/` layer provides tokens and native button, input,
textarea, badge, and panel components. Customize `tokens.stylex.ts` or supply a
StyleX theme. The demo adds responsive layout, keyboard focus, validation states,
and logical spacing for RTL. Its Vite setup uses `@stylexjs/unplugin`; consumers
using another design system need neither StyleX nor these components.

```tsx
import {useMessageEditor} from '@formatjs/editor'

function TranslationEditor({messages, onMessageChange}) {
  const editor = useMessageEditor({messages, onMessageChange})
  return (
    <YourTextArea
      label="Translation"
      value={editor.selectedMessage?.translatedMessage ?? ''}
      onValueChange={editor.setTranslation}
      invalid={!!editor.translation?.error}
    />
  )
}
```

Use your design system's controls and localize their labels in the consumer.
`Editor` also accepts a render function as `children` with the same state.
Neither API adds elements or requires a provider.

- `messages` is controlled; `onMessageChange` receives the edited message.
  Apply it to the parent catalog by ID. Invalid ICU text is preserved for editing.
- `selectMessage`, `selectedMessage`, `query`, and `setQuery` control navigation.
  General search covers IDs and the selected source/translation text scope.
  `searchMode` defaults to case-insensitive partial matching; exact mode compares
  the complete selected field, not a word boundary. Exact mode accepts a complete
  ID, plus long (at least eight-character) ID fragments so generated ID suffixes
  remain discoverable without short text queries accidentally matching IDs.
  Filtering does not discard selection or edits. A missing selection falls back to the first
  catalog message; an empty catalog has no selection.
- `setTranslation`, `copySource`, and `clearTranslation` edit the selected message.
  Copy means copying source text into the translation, not the system clipboard.
- `source` and `translation` expose `{ast, error}` parse results. The AST retains
  all plural/select branches, rich-text tags, and skeletons. `Message` passes the
  same result to its render function; `parseMessage` is available without React.

Message IDs must be unique within a catalog. Remount the editor when switching
catalogs if selection and search should reset. Persistence and validation policy
(such as forbidding saves with ICU errors) belong to the consumer.

This replaces the WIP Material UI app entry point. Import `Editor` or
`useMessageEditor`; mount `EditorDemo` explicitly for the example view. Standalone
entry points use React's `createRoot`. No Material UI dependency remains.

Run `bazel test //packages/editor:unit_test` for state and renderer coverage.
See [visual tests](vrt/README.md) for browser coverage and baseline updates.

## Translation workflow

`useTranslationEditor` layers draft storage and persistence on `useMessageEditor`.
The existing `Editor`, `Message`, and `useMessageEditor` APIs stay unchanged.
It adds no DOM, styling, provider, or network dependency.

```tsx
const workflow = useTranslationEditor({
  messages, // {id, defaultMessage, description?, catalogs?, sources?, locations?, translations}
  locales: ['fr', 'ru'],
  defaultLocale: 'fr',
  pageSize: 100,
  onSave: async update => {
    await persist(update) // {id, locale, translation}
    setMessages(current =>
      current.map(message =>
        message.id === update.id
          ? {
              ...message,
              translations: {
                ...message.translations,
                [update.locale]: update.translation,
              },
            }
          : message
      )
    )
  },
})
```

Use `workflow.editor` for editing/search/selection, `pageMessages` for the current
page, and `setLocale`, `setCatalog`, `setSource`, `setStatus`, and `setPage` for
navigation. `selectedMessage` exposes catalog, source, and source-location context. Status filters
reflect saved translations, so typing does not move a message out of the list.
Locales may load asynchronously; an absent selection falls back to the first
available locale. Pagination clamps when messages or page size change.

General search defaults to case-insensitive partial matching across source and the
current translation. `setSearchScope` selects source, translation, or both, and
`setSearchMode('exact')` requires the complete selected text field to equal the
query. ID lookup is an explicit exception: identifiers remain case-insensitive
partial matches in partial mode; exact mode also accepts complete IDs and long
(at least eight-character) ID fragments. The independent
`descriptionQuery` / `setDescriptionQuery` pair matches descriptions only by
splitting whitespace and requiring every term in the same description, irrespective
of order or adjacency. General and description queries are conjunctive. Changing a
query, scope, or mode resets workflow pagination.

`matchesMessageSearch` and `matchesDescriptionSearch` expose the same semantics for
server-side catalogs. A server supplies only the translations for selected locales;
hidden locale values therefore cannot broaden translation search. Optional metadata
(for example source locations) is partial in partial mode and whole-value in exact
mode.

`hasTranslationForEveryLocale(translations, locales)` and
`matchesMessageStatus(translations, locales, status)` expose the multi-locale
status contract: translated means a defined entry exists for every selected locale (including an
empty string),
while missing means at least one selected locale has no entry.

`useTranslationLayout({storageKey})` supplies a grid-by-default `grid | list`
preference. It restores and writes browser localStorage when available, tolerates
unavailable storage, and accepts a storage adapter for non-browser hosts and tests.

Each active project owns its drafts, reset baselines, errors, and pending saves,
keyed by message ID and locale. Switching messages, filters, or locales retains drafts. `save()` validates
the selected draft, ignores duplicate submissions for that key, and reports
failure through `saveError`. A completed save updates only its submitted key;
newer edits remain dirty. Update controlled messages after persistence succeeds.
Clean drafts adopt external changes; dirty drafts retain their text. `reset()`
restores the latest saved baseline. Without projects, remount when switching
unrelated datasets that reuse message IDs, or when discarding all drafts.

### Multiple locale views

Mount one workflow above your locale views. `getTranslation(id, locale)` exposes
the value, baseline, validation, save feedback, and actions for that pair, sharing
the same draft store as the selected-message API:

```tsx
const draft = workflow.getTranslation(messageId, locale)
if (!draft) return null
return (
  <YourTextArea
    value={draft.value}
    onValueChange={draft.setTranslation}
    invalid={!!draft.validationError}
  />
)
```

Each view can call `draft.reset()` and `draft.save()` independently. Hiding or
unmounting a view preserves its draft while the owning workflow remains mounted.
Keep available locales in the workflow's `locales` option; choose which views
to display in your UI. The getter returns `undefined` for IDs or locales absent
from the current options. Drafts survive their temporary removal, including saves
that complete while a message is outside a loaded page.

### Save results and context

`save(context?)` resolves to a discriminated result. Successful persistence returns
`{status: 'saved', value}` with the value returned by `onSave`. Failures return
`{status: 'failed', error}` and also populate `saveError`. Validation failures return
`{status: 'invalid', validationError}`. Saves that do not call persistence return
`{status: 'skipped', reason}`, where the reason is `unavailable`, `unchanged`, or
`pending`. The pending guard is scoped to a message/locale pair, so different pairs
can save concurrently.

The optional caller context and persistence result are generic types:

```tsx
type SaveContext = {intent: 'save' | 'review'}
type Receipt = {revision: string}

const workflow = useTranslationEditor<SaveContext, Receipt>({
  messages,
  locales,
  onSave: async (update, snapshot) => {
    return persist(update, {
      intent: snapshot.context?.intent ?? 'save',
      previousTranslation: snapshot.baselineTranslation,
      source: snapshot.source,
    })
  },
})

const result = await workflow.save({intent: 'review'})
if (result.status === 'saved') showReceipt(result.value.revision)
```

`onSave` receives the submitted translation and a frozen metadata object containing
the source, baseline translation, and context. Draft state and its `save` action
are render snapshots: retaining an action for a confirmation dialog retains that
translation, source, and baseline even if selection or edits subsequently change.
Context is passed by reference, not cloned; pass immutable context values.
Persistence policy, confirmation UI, and receipt presentation remain with the
consumer.

Existing one-argument `onSave` callbacks and callers that await or ignore `save()`
continue to work. Callers that explicitly annotate `save()` as `Promise<void>`
must change that annotation to `Promise<TranslationSaveResult>` (with their result
type parameter, if needed).

`validateTranslation(source, translation)` returns `null` or a localizable error
code: `empty`, `invalid-source`, `invalid-translation`, or `structure`. It checks
arguments, tag nesting, formatting styles, select branches, plural type/offset,
and exact selectors. Locale-specific plural categories are allowed; new
categories inherit the source `other` branch's argument contract. Repeated
placeholders do not change that contract. Validation is structural, not a check
of translation quality.

### Projects and sources

One editor deployment can serve several independent translation workspaces, each
fed by several upload streams. The workflow models both without loading data:

- `projects` lists selectable workspaces as `{id, label, description?}`. The
  active project is `project` (controlled) or `defaultProject` (uncontrolled) and
  falls back to the first entry. `setProject(id)` resets paging, selection, and
  the catalog/source filters, calls `onProjectChange(id)`, and returns
  `{status: 'changed', project}`. Selecting the active project returns
  `{status: 'unchanged'}`; an unknown ID returns
  `{status: 'blocked', reason: 'unknown-project'}`. While any draft is unsaved the
  change is refused with `{status: 'blocked', reason: 'unsaved-drafts'}` so nothing
  is discarded silently; after confirmation, call
  `setProject(id, {discardDrafts: true})` to drop every draft and switch. The hook
  never fetches: supply the new project's `messages`, `locales`, and `onSave` from
  `onProjectChange`. Locale, status, and search text are kept because they usually
  carry over between workspaces. Each project activation starts with fresh draft
  and pending-save state, including controlled `project` changes and returning to
  a previous project. In-flight saves still settle for their callers, but cannot
  update the active project's baselines, errors, or save guards. Retained draft
  handlers from a previous activation become unavailable.
- `message.sources` names the upload streams (for example branches) that currently
  include a message, distinct from `catalogs`, which are build units. `sources`
  aggregates them, `source` / `setSource` filter by one stream (the empty string
  shows every source, as with `catalog`), and the filter composes with status,
  catalog, and search. Changing it resets pagination.
- `SourceLocation` accepts optional `source`, `repository`, and `revision`
  metadata next to `file`, `start`, and `end`.

```tsx
const workflow = useTranslationEditor({
  messages,
  locales,
  onSave,
  projects: [
    {id: 'web', label: 'Web app'},
    {id: 'mobile', label: 'Mobile app'},
  ],
  project: activeProject,
  onProjectChange: loadProject,
})

function switchProject(id: string) {
  const result = workflow.setProject(id)
  if (result.status === 'blocked' && result.reason === 'unsaved-drafts') {
    if (confirm('Discard unsaved translations?'))
      workflow.setProject(id, {discardDrafts: true})
  }
}
```

`formatSourceLocation(location)` returns the plain `file`, `file:start`, or
`file:start–end` text used by `MessageContext`. `resolveSourceLocationHref`
builds a link for the same location, or `undefined` when no link can be built:

```tsx
import {resolveSourceLocationHref} from '@formatjs/editor'

const href = resolveSourceLocationHref(location, {
  baseUrl: 'https://git.example.com/{repository}/blob/{revision}',
  revision: 'main', // fallback when the location carries none
})
// https://git.example.com/acme/web/blob/main/src/home.tsx#L12-L18
```

Without `baseUrl` the resolver returns `undefined`, so locations render as text
by default. A string base may contain `{repository}` and `{revision}`
placeholders, filled from the location or the option fallbacks; a missing value
yields `undefined` rather than a broken link. A function base receives the
location (including its `source`) and returns a base or `undefined`. Path
segments are URI-encoded and the line fragment defaults to `L{start}` /
`L{start}-L{end}`; `lineFragment(start, end)` adapts it to other hosts.

The optional `TranslationEditorDemo` in `demo/workflow-demo.tsx` uses the public
`TranslationEditorView` with a StyleX component adapter and localized labels. It includes locale/catalog/status filters,
pagination, source locations, localized validation, reset, and save feedback.
Supply an `IntlProvider` and the same StyleX Vite integration used by the demo.
It is separate from the headless entry point; consumers can use any design system.

## Reusable UI with your design system

Import `TranslationEditorView`, `MessageList`, `SourceMessage`, and
`TranslationField` from `@formatjs/editor/ui`. This separate entry point owns
message-row selection wiring, field labels and error descriptions, draft status,
and copy/reset/save controls. It ships native controls and uses React plus the package's existing ICU parser. The headless root does not import the UI, StyleX, icons, or React Intl.

Mount one workflow above the views and pass its existing drafts:

```tsx
import {useTranslationEditor} from '@formatjs/editor'
import {TranslationEditorView} from '@formatjs/editor/ui'

const workflow = useTranslationEditor({messages, locales, onSave: persist})
const selected = workflow.selectedMessage
return (
  <TranslationEditorView
    messages={workflow.pageMessages}
    selectedMessage={selected}
    onSelect={workflow.editor.selectMessage}
    search={{
      value: workflow.editor.query,
      onValueChange: workflow.editor.setQuery,
    }}
    translations={
      selected
        ? visibleLocales.map(locale => {
            const draft = workflow.getTranslation(selected.id, locale)!
            return {
              locale,
              draft,
              onSave: () => {
                void draft.save()
              },
            }
          })
        : []
    }
  />
)
```

`visibleLocales` must be a subset of the workflow's available `locales`. Hiding a
view does not remove its draft. The view does not create a workflow or own
selection, fetching, filtering, pagination, locale visibility, or persistence.
For server-side search, pass the loaded page directly as `messages`, your search
value/callback as `search`, and your externally selected detail as
`selectedMessage`. Selection can remain outside the loaded page. `loading` marks
navigation busy and displays a status; it does not clear the controlled list.
Pass `descriptionSearch` for a separately controlled description-only field and
`searchOptions` for controlled scope/exactness UI. The view does not combine or
debounce requests; those data-source concerns remain with the caller.

Pass `projects={{projects, value, onChange}}` to render the `ProjectPicker`
adapter in the toolbar when more than one project exists, and
`sourceFilter={{sources, value, onChange}}` to render the `SourceFilter` adapter
when any source exists; both precede `filters`. Rows list each message's
`sources` through the `SourceBadge` adapter, and `renderMessage` receives them as
`state.sources` for custom rows. Without this metadata nothing new is rendered.

### Component adapters

`EditorDesignSystemProvider` accepts partial overrides of `EditorComponents`: `Button`,
`TextInput`, `TextArea`, `MessageRow`, `Panel`, and `Layout`, plus the optional tool
adapters described below. Unspecified or explicitly `undefined` entries
inherit from the nearest provider, falling back to `nativeEditorComponents`. Adapters map a design system's control API to
semantic `onPress`, `onSelect`, and `onValueChange` callbacks. Define adapters at
module scope so React preserves focus and control state between edits:

```tsx
import {
  EditorDesignSystemProvider,
  useEditorDesignSystem,
  type EditorComponents,
} from '@formatjs/editor/ui'
import {Button, Textarea} from './controls'

const components: Partial<EditorComponents> = {
  Button: ({onPress, ...props}) => (
    <Button {...props} onClick={() => onPress()} />
  ),
  TextArea: ({onValueChange, ...props}) => (
    <Textarea {...props} onValueChange={onValueChange} />
  ),
}
```

Configure the design system once around your application or editor subtree:

```tsx
function EditorWorkspace() {
  return (
    <EditorDesignSystemProvider components={components}>
      <TranslationEditorView {...viewProps} />
      <CustomToolbar />
    </EditorDesignSystemProvider>
  )
}

function CustomToolbar() {
  const {Button} = useEditorDesignSystem()
  return (
    <Button variant="secondary" onPress={openReview}>
      Review
    </Button>
  )
}
```

All built-in views and downstream consumers use `useEditorDesignSystem()`;
there is no component-registry prop on individual views. The hook returns the
resolved, read-only `ResolvedEditorComponents` contract, including native defaults for every optional tool adapter. Providers are React-tree scoped,
so sibling editors (and separate server-rendered trees) do not share mutable
configuration. Nested providers override only specified components and inherit
the rest. Changing the registry updates consumers; keeping each component type
stable preserves field focus and local state. No provider is needed for native
controls.

Each component has an exported props contract:

| Component                              | Inputs                                                                                                                              | Output callback                      |
| -------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------ |
| `Button` / `EditorButtonProps`         | `children`, `variant`, optional `disabled`                                                                                          | `onPress(): void`                    |
| `TextInput` / `EditorTextInputProps`   | `id`, `value`, `type` (`text` or `search`), optional disabled/error-description attributes                                          | `onValueChange(value: string): void` |
| `TextArea` / `EditorTextAreaProps`     | `id`, `value`, `minRows` / `maxRows` bounds (one and ten by default), optional legacy `rows`, disabled/error-description attributes | `onValueChange(value: string): void` |
| `MessageRow` / `EditorMessageRowProps` | `children`, controlled `selected`                                                                                                   | `onSelect(): void`                   |
| `Panel` / `EditorPanelProps`           | `children`, accessible `label`, `kind` (`source` or `translation`)                                                                  | None; layout only                    |
| `Layout` / `EditorLayoutProps`         | `toolbar`, `navigation`, `content`, optional `sidebar` nodes                                                                        | None; layout only                    |

`EditorInputProps` defines the shared input attributes explicitly: `id`, `value`,
`onValueChange`, optional `disabled`, `aria-invalid`, and `aria-describedby`.
Callbacks never receive DOM events. Inputs remain controlled; callbacks request
a change and the caller supplies the next value. Disabled buttons must not invoke
`onPress`. Panel and Layout do not invent interaction callbacks.

The complete StyleX adapter lives in `demo/design-system/editor-components.tsx`;
its layout, tokens, and native-control wrappers are not bundled into the package.

Adapter requirements:

- Inputs forward `id`, `value`, `disabled`, `aria-invalid`, and
  `aria-describedby` to their focusable control. They report strings through
  `onValueChange` and stay associated with the view's visible label. Textarea
  adapters honor `minRows` and `maxRows` by growing and shrinking with controlled
  content, then scrolling above the maximum. The native adapter also resizes when its width
  changes.
- Buttons honor `disabled`, support keyboard activation, and do not submit a
  surrounding form. `onPress` and `onSelect` take no event argument.
- Message rows expose selection (the native adapter uses `aria-current`) and
  preserve keyboard activation. Icons and selection styling belong in the adapter.
- Panels retain their accessible label and render their children. Layout receives
  `toolbar`, `navigation`, and `content` nodes, which it can arrange responsively.
  Preserve a meaningful reading and keyboard order.

The reusable pieces retain semantic labels, headings, lists, alerts, and status
nodes. Adapters control the interactive controls and outer presentation; use the
standalone pieces when a different page composition is needed.

### Reusable translation tools

`LocalePicker`, `MessagePreview`, `CopyTextButton`, and `MessageContext` are also
exported from `@formatjs/editor/ui`. They use the same `EditorDesignSystemProvider`
and work independently or inside the composed view's slots:

```tsx
import {
  CopyTextButton,
  LocalePicker,
  MessageContext,
  MessagePreview,
} from '@formatjs/editor/ui'

function TranslationTools() {
  return (
    <>
      <LocalePicker
        locales={availableLocales}
        selectedLocales={selectedLocales}
        onChange={setSelectedLocales}
        getLocaleLabel={locale => displayNames.of(locale) ?? locale}
        renderLocaleLabel={(locale, label) => (
          <>
            <strong>{locale}</strong> {label}
          </>
        )}
      />

      <MessagePreview message={draft.value} />
      <CopyTextButton value={draft.value} label="translation" />
      <MessageContext message={selectedMessage} copyCatalogs copyLocations />
    </>
  )
}
```

- **LocalePicker** reports unique available locale codes in input order through
  `onChange(locales: string[])`. Selection is controlled; duplicate and unavailable
  selections do not distort select-all or mixed state. A selection change drops
  unavailable codes. The picker uses unique label/control IDs and balanced,
  contiguous columns that collapse without changing reading order. Empty lists
  disable select-all. `getLocaleLabel` defaults to the code so display language
  stays explicit. `labels` overrides `title`, `empty`, `clear`, and the formatter
  callbacks `selectAll(count)`, `selected(count)`, and `trigger(summary)`.
  `renderLocaleLabel(locale, label)` adds visual structure while
  `getLocaleLabel` remains the plain accessible text.
- **MessagePreview** shows ICU structure, not a formatted sample result: all plural
  and select branches, ordinal types, plural offsets, rich-text tags, and exact
  number/date/time format tokens (including skeletons). Literals retain whitespace;
  tags are displayed as text, never executed as HTML. Incomplete syntax produces
  an alert; `formatError(error)` can localize its contents. No argument values are
  required, and empty text is valid.
- **CopyTextButton** copies `value` verbatim through the browser Clipboard API.
  `writeText(value): Promise<void>` can supply a different clipboard implementation,
  including a host-specific fallback. Unsupported access and rejected writes show
  failure feedback, never success. Pending writes disable the control. Changing
  the value or writer, or unmounting, invalidates old results and callbacks.
  `onCopy(value)` and `onError(error, value)` report completed current requests.
  Feedback expires after `feedbackDurationMs` (default 1500); `labels` provides
  `copy`, `copying`, `copied`, and `failed` formatters receiving the supplied label.
  Native clipboard access happens only when the user presses the button.
- **SourceMessage** and `TranslationEditorView` accept `copySource`,
  `copyDescription`, and shared `copyOptions`. They render distinct controls beside
  the corresponding source and description text and copy the exact raw value.
  The description row and action are omitted when no description is present.
- **MessageContext** renders an ID, optional description, catalogs, sources, and
  source locations from the existing `EditorMessage` metadata contract. Locations
  render as plain text with optional start/end ranges; `renderLocation(location, text)`
  can customize them, for example by wrapping the text in a link built with
  `resolveSourceLocationHref`. `copyId` defaults to true and `copyOptions` passes clipboard
  callbacks, labels, writer, and timing to copy controls. `copyCatalogs`,
  `copySources`, and `copyLocations` opt exact metadata values into the same feedback
  path. `labels` also exposes their copy-label formatters. A missing message clears
  the content; absent metadata sections are omitted.

`hasMeaningfulIcuStructure(message)` returns true only when parsing succeeds and the
AST contains a non-literal element (arguments, selectors, formatters, pound tokens,
or rich-text tags). Use it to omit structural preview chrome for plain literals,
escaped braces, and incomplete drafts while keeping validation feedback separate.

Tool adapters are optional in `EditorComponents`, so existing complete registries
remain valid. The hook resolves all of them to native defaults. Override them in
one provider to use the same design system across fields and standalone tools:

| Adapter / props                                        | Inputs                                                                                  | Output callback                     |
| ------------------------------------------------------ | --------------------------------------------------------------------------------------- | ----------------------------------- |
| `Checkbox` / `EditorCheckboxProps`                     | `id`, `checked` (boolean or `indeterminate`), optional `disabled`                       | `onCheckedChange(checked: boolean)` |
| `LocalePickerLayout` / `EditorLocalePickerLayoutProps` | `id`, `title`, `summary`, `triggerLabel`, `open`, `controls`, ordered `columns`         | `onOpenChange(open: boolean)`       |
| `PreviewToken` / `EditorPreviewTokenProps`             | `children`, `kind` (argument, number, date, time, tag, selector, plural, pound, syntax) | None                                |
| `CopyButton` / `EditorCopyButtonProps`                 | `label`, `status` (idle, copying, copied, error), `disabled`                            | `onPress()`                         |
| `Metadata` / `EditorMetadataProps`                     | Accessible `label`, `children`                                                          | None                                |
| `SearchControls` / `EditorSearchControlsProps`         | Controlled `mode`, `scope`, localized labels                                            | `onModeChange`, `onScopeChange`     |
| `ProjectPicker` / `EditorProjectPickerProps`           | `projects`, controlled `value`, accessible `label`, optional `disabled`                 | `onChange(projectId: string)`       |
| `SourceFilter` / `EditorSourceFilterProps`             | `sources`, controlled `value` (empty for all), `label`, `allLabel`, optional `disabled` | `onChange(source: string)`          |
| `SourceBadge` / `EditorSourceBadgeProps`               | `source` text, accessible `label`                                                       | None                                |

Checkbox adapters forward IDs, expose mixed state, honor disabled state, and report
booleans without DOM events. Project pickers and source filters are keyboard-operable
selection controls that report IDs, never DOM events; the native implementations are
`<select>` elements. Source badges are noninteractive text, since they render inside
the message-row selection control. Locale-picker layouts can use a popover, disclosure,
or dialog: they own open-state interaction, focus handling, and responsive layout,
while preserving column order and rendering every control. Copy-button adapters
can map status to icons, but must retain the accessible label and must not submit
forms. Preview-token adapters render children as text/content, never raw HTML.
The tools demo (`demo/tools-demo.tsx`, browser fixture `/?tools=1`) combines these
components with the StyleX registry.

### Custom message rows and composed layouts

`MessageList` and `TranslationEditorView` infer your message type from `messages`,
so row renderers retain application metadata without casts. `renderMessage` receives
`(message, {selected})` and returns **noninteractive** content inside the existing
selection control. `renderMessageActions` receives the same inputs and renders
sibling controls in the list item; pressing an action does not select the row.
Actions should have accessible names and use non-submitting buttons. The library
continues to own row keys, selection callbacks, list semantics, and search wiring.
Omit a renderer for the standard content; return `null` to suppress that slot.

```tsx
const messages = [
  {id: 'greeting', defaultMessage: 'Hello {name}', translatedCount: 3},
]

function CatalogEditor() {
  const {Button} = useEditorDesignSystem()
  return (
    <TranslationEditorView
      messages={messages}
      selectedId={selectedId}
      selectedMessage={loadedDetail}
      onSelect={selectMessage}
      translations={translations}
      listSummary={<output>{total} results</output>}
      renderMessage={(message, {selected}) => (
        <>
          <span>{message.defaultMessage}</span>
          <span>{message.translatedCount} translations</span>
          {selected && <span>Selected</span>}
        </>
      )}
      renderMessageActions={message => (
        <Button variant="secondary" onPress={() => openReview(message.id)}>
          Review {message.id}
        </Button>
      )}
      renderTranslations={fields => <div className="locale-grid">{fields}</div>}
      renderContent={content => (
        <section aria-label="Translation details">
          {content}
          <p>Drafts remain available when you hide a locale.</p>
        </section>
      )}
      sidebar={<SourceMetadata message={loadedDetail} />}
      emptyState={<output>Loading message details…</output>}
    />
  )
}
```

`selectedId` controls list highlighting independently of fetched detail; it defaults
to `selectedMessage?.id`. `selectedMessage` can remain outside the loaded page.
`listSummary` appears after search options and before the rows/loading status. Lists remain
caller-controlled: passing `loading` does not clear existing rows.

`renderTranslations` wraps the generated locale fields (including an empty array)
when a message is selected. `renderContent` wraps the whole detail region, including
notices and the empty state. These are render functions, not component types;
keep any component types they return stable so fields retain focus. The wrappers
must render their provided children to retain the built-in editing UI. Draft
lifetime still belongs to the caller's workflow.

`sidebar` is passed separately to the context's `Layout` adapter, which chooses
its placement and responsive behavior. Layout adapters must render this optional
prop to support sidebars; existing adapters that do not use sidebars remain valid.
`emptyState` replaces the default no-selection status (`null` suppresses it).
Per-locale `translations[].labels` override shared labels, with validation labels
merged individually, so locale-specific save labels do not drop shared errors.

### Application slots and localization

`filters`, `pagination`, `context`, and `notice` accept React nodes. Supply your
own locale picker or filter controls in `filters`; no native-select API is
imposed on applications with multi-select or asynchronous selectors.
`sourcePreview` and each translation's `preview` can render a custom preview.
Each translation also accepts a readable `label` and an `actions` slot (`null`
suppresses default actions).

A translation's `onSave` is a command callback. It can open a confirmation dialog
that retains the supplied draft's `save` action, then supply typed context and
handle the returned result. The view never calls persistence itself or interprets
application receipts. Without `onSave`, default actions include copy and reset
but no save button. Validation and pending state disable the default save button;
custom action slots own their own disabled/confirmation behavior.

All built-in strings can be overridden through `labels`, including individual
`labels.validation` entries and the `project`, `sourceFilter`, `allSources`, and
`sourceBadge(source)` strings used by the project and source controls. Supply already-localized strings from your preferred
library. The workflow demo demonstrates a React Intl consumer without making
`IntlProvider` a requirement for the public UI.

## Browser interaction tests

Write native Playwright `*.spec.ts` files in `packages/editor/vrt/`. The
runner supplies `baseURL`, so specs can use `page.goto('/')`,
accessible locators, clicks, and web-first assertions. VRT captures are generated from the `.visual.tsx` module. Both targets use the built application. E2E, component tests, and VRT use the same declared Linux runtime with `execution = "local"` namespaces; provisioning is documented in the browser setup guide.

```sh
bazel test //packages/editor/vrt:browser_tests
```

E2E covers editing, search, selection, copy/clear, ICU error recovery, locale
drafts, and saving. It uses checksum-pinned Chromium and declared fixtures in a native Bazel test action on isolated Linux. Bazel retries and repeated runs launch Chromium again. See [browser setup](vrt/README.md).
CI should explicitly select both `e2e_test` and `visual_test`. Failures retain
JUnit, screenshots, and Playwright traces in undeclared test outputs.

## Component browser tests

`component_test` runs Playwright 1.63 native `mount()` specs for the real editor. The typed
`editor.visual.tsx` uses the existing provider shell and demo; `gallery.tsx` owns
mount/update/unmount. The tests check provider updates without losing a draft,
clear, ICU validation, and isolation between mounts.

`component_browser_test` consumes the built gallery and compiled component specs.
E2E uses a compiled custom server adapter serving the same built app. The runtime
selects compiled `*.browser.spec.js` separately from E2E `*.spec.js` and generated
VRT captures. CI should explicitly run all three
browser targets through the `Editor browser tests` workflow. Screenshot baselines and updates remain in `visual_test`.

The default export of `editor.visual.tsx` is a `ComponentVisualModule`: it declares
renderable cases, browser-side capture hooks, and VRT options. The gallery registers
that module with `installVisualGallery`. The shared runtime generates all six
screenshot tests; no `editor.visual.spec.ts` is maintained. Interaction tests stay
in `editor.browser.spec.tsx`, and the existing PNG names remain explicit in the
visual declarations.
