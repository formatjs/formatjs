import {test, expect} from 'vitest'
import {extract} from '#packages/cli-lib/extract'
import {type MessageDescriptor} from '#packages/cli-lib/types'
import {join} from 'path'

test('vue_extractor', async function () {
  let messages: MessageDescriptor[] = []
  const fixturePath = join(import.meta.dirname, './fixtures/comp.vue')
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

test('vue_extractor for bind attr', async function () {
  let messages: MessageDescriptor[] = []
  const fixturePath = join(import.meta.dirname, './fixtures/bind.vue')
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
