import {describe, expect, it} from 'vitest'
import {extractHeadings, getActiveHeadingId} from '../src/utils/toc'

describe('extractHeadings', () => {
  it('extracts h2 and h3 headings with ids and strips header-link anchors', () => {
    const container = document.createElement('div')
    container.innerHTML = `
      <h1 id="cli">CLI<a class="header-link" href="#cli">#</a></h1>
      <h2 id="installation">Installation<a class="header-link" href="#installation">#</a></h2>
      <h3 id="format-path"><code>--format [path]</code><a class="header-link" href="#format-path">#</a></h3>
      <h4 id="ignored-h4">Ignored H4<a class="header-link" href="#ignored-h4">#</a></h4>
      <h2>No ID Heading</h2>
      <h2 id="linting">Linting<a class="header-link" href="#linting">#</a></h2>
    `

    expect(extractHeadings(container)).toEqual([
      {id: 'installation', text: 'Installation', level: 2},
      {id: 'format-path', text: '--format [path]', level: 3},
      {id: 'linting', text: 'Linting', level: 2},
    ])
  })

  it('returns an empty array when no matching headings exist', () => {
    const container = document.createElement('div')
    container.innerHTML = '<p>Plain paragraph</p>'
    expect(extractHeadings(container)).toEqual([])
  })
})

describe('getActiveHeadingId', () => {
  it('returns null when there are no headings', () => {
    expect(getActiveHeadingId([])).toBeNull()
  })

  it('returns the first heading when all headings are below the activation offset', () => {
    expect(
      getActiveHeadingId([
        {id: 'intro', top: 200},
        {id: 'usage', top: 600},
      ])
    ).toBe('intro')
  })

  it('returns the last heading at or above the activation offset', () => {
    expect(
      getActiveHeadingId([
        {id: 'intro', top: -300},
        {id: 'installation', top: 40},
        {id: 'linting', top: 120},
        {id: 'compilation', top: 121},
      ])
    ).toBe('linting')
  })
})
