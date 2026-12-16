export interface TocHeading {
  id: string
  text: string
  level: 2 | 3
}

/**
 * Extracts h2 and h3 headings with IDs from a rendered document container,
 * excluding auto-appended `.header-link` anchor text (e.g. `#`).
 */
export function extractHeadings(container: ParentNode): TocHeading[] {
  const elements =
    container.querySelectorAll<HTMLHeadingElement>('h2[id], h3[id]')
  const headings: TocHeading[] = []

  for (const el of elements) {
    const id = el.id.trim()
    if (!id) {
      continue
    }

    const level = el.tagName === 'H3' ? 3 : 2
    const clone = el.cloneNode(true) as HTMLElement
    for (const anchor of clone.querySelectorAll('.header-link')) {
      anchor.remove()
    }
    const text = (clone.textContent ?? '').replace(/\s+/g, ' ').trim()
    if (!text) {
      continue
    }

    headings.push({id, text, level})
  }

  return headings
}

/**
 * Computes the currently active heading ID given heading top offsets relative
 * to the scroll container viewport. Picks the last heading whose top is at or
 * above `activationOffset`, falling back to the first heading.
 */
export function getActiveHeadingId(
  positions: ReadonlyArray<{id: string; top: number}>,
  activationOffset = 120
): string | null {
  if (positions.length === 0) {
    return null
  }

  let active = positions[0].id
  for (const item of positions) {
    if (item.top <= activationOffset) {
      active = item.id
    } else {
      break
    }
  }
  return active
}
