import {test, expect} from 'vitest'
import {extract} from '#packages/cli-lib/extract'
import {
  extractSourcesWithNative,
  type NativeMessageDescriptor,
} from '#packages/cli-lib/native'
import {type MessageDescriptor} from '#packages/cli-lib/types'
import {join} from 'path'

test('svelte_extractor', async function () {
  let messages: MessageDescriptor[] = []
  const fixturePath = join(import.meta.dirname, './fixtures/comp.svelte')
  await extract([fixturePath], {
    onMsgExtracted(_, msgs) {
      messages = messages.concat(msgs)
    },
    overrideIdFn: '[contenthash:5]',
    throws: true,
  })
  expect(messages).toMatchSnapshot()
})

test('svelte_extractor for bind attr', async function () {
  let messages: MessageDescriptor[] = []
  const fixturePath = join(import.meta.dirname, './fixtures/bind.svelte')
  await extract([fixturePath], {
    additionalFunctionNames: ['$formatMessage'],
    onMsgExtracted(_, msgs) {
      messages = messages.concat(msgs)
    },
    overrideIdFn: '[contenthash:5]',
    throws: true,
  })
  expect(messages).toMatchSnapshot()
})

test('svelte_extractor for FormattedMessage components', async function () {
  const result = extractSourcesWithNative(
    [
      {
        filename: 'formatted-message.svelte',
        source: `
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
`,
      },
    ],
    {
      additionalComponentNames: ['CustomMessage'],
      throws: true,
    },
    false
  )
  const messages: MessageDescriptor[] = result.files[0].messages.map(
    (message: NativeMessageDescriptor) => ({
      ...message,
      id: message.id || `generated:${message.defaultMessage}`,
    })
  )
  expect(messages).toEqual([
    {
      id: 'abc',
      defaultMessage: 'Abcdefghi',
      description: 'The beginning of the alphabet',
    },
    {
      id: 'generated:Custom Svelte message',
      defaultMessage: 'Custom Svelte message',
      description: {source: 'custom'},
    },
  ])
})
