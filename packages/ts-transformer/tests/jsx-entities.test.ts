import {
  decodeJsxEntities,
  transform,
  type MessageDescriptor,
  type Opts,
} from '#packages/ts-transformer/index.js'
import {API} from 'typescript/sync'
import {afterAll, describe, expect, it, test} from 'vitest'

const api = new API()
afterAll(() => {
  api.close()
})

function extract(source: string, opts: Opts = {}) {
  const messages: MessageDescriptor[] = []
  const code = transform(source, {
    api,
    overrideIdFn: '[sha512:contenthash:base64:6]',
    onMsgExtracted: (_, extracted) => messages.push(...extracted),
    ...opts,
  })
  return {code, messages}
}

describe('decodeJsxEntities', () => {
  test.each([
    ['&amp;&lt;&gt;&quot;&apos;', `&<>"'`],
    ['&#39;&#x27;&#x1F600;&#8217;', `''\u{1F600}\u2019`],
    ['&nbsp;&copy;&hellip;&lang;', '\u00a0\u00a9\u2026\u2329'],
    ['&amp;lt;', '&lt;'],
    ['AT&T &unknown; &check; &amp', 'AT&T &unknown; &check; &amp'],
    ['&#X27; &#; &#x; &#x110000;', '&#X27; &#; &#x; &#x110000;'],
    ['&constructor;', '&constructor;'],
  ])('%s', (source, expected) => {
    expect(decodeJsxEntities(source)).toBe(expected)
  })
})

describe('entities in JSX attributes', () => {
  it('extracts the decoded message, description and id', () => {
    expect(
      extract(`<>
        <FormattedMessage defaultMessage="Fish &amp; chips" description="d" />
        <FormattedMessage id="a&amp;b" defaultMessage="It&#39;s" description="1 &lt; 2"></FormattedMessage>
      </>`).messages
    ).toEqual([
      {id: 'KTJyj1', defaultMessage: 'Fish & chips', description: 'd'},
      {id: 'a&b', defaultMessage: "It's", description: '1 < 2'},
    ])
  })

  it('does not decode strings in expressions', () => {
    expect(
      extract(`<>
        <FormattedMessage defaultMessage={'raw &amp; text'} />
        {intl.formatMessage({defaultMessage: 'raw &amp; text'})}
      </>`).messages.map(m => m.defaultMessage)
    ).toEqual(['raw &amp; text', 'raw &amp; text'])
  })

  test.each([
    `<FormattedMessage defaultMessage="Fish &amp; chips" />`,
    `<FormattedMessage defaultMessage="&quot;a&quot; &apos;b&apos; &amp;lt; &amp;#39; AT&T" />`,
    `<FormattedMessage id="&amp;lt;" defaultMessage="a" />`,
    `<FormattedMessage defaultMessage={'raw &amp; text'} />`,
    `<FormattedMessage defaultMessage="C:\\new &#8217;&nbsp;\u00e9" />`,
  ])('emits code that still has the same message: %s', source => {
    const {code, messages} = extract(source, {preserveWhitespace: true})
    expect(extract(code, {preserveWhitespace: true}).messages).toEqual(messages)
  })

  it('compiles the decoded message to AST', () => {
    const {code} = extract(
      `<FormattedMessage defaultMessage="Fish &amp; chips" />`,
      {ast: true}
    )
    expect(code).toContain('"Fish & chips"')
  })
})
