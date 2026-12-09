import {IsObject} from '#packages/ecma262-abstract/IsObject.js'
import {TypeErrorConstructor} from '#packages/ecma262-abstract/intrinsics.js'

type LocaleBrandReader = (value: object) => string | undefined
interface WeakRefLike<T extends object> {
  deref(): T | undefined
}
type WeakRefConstructorLike = new <T extends object>(
  target: T
) => WeakRefLike<T>
interface ReaderNode {
  read: LocaleBrandReader
  next: ReaderNode | undefined
}
interface WeakReaderNode {
  read: WeakRefLike<LocaleBrandReader>
  next: WeakReaderNode | undefined
}
interface ReaderRegistry {
  readers: ReaderNode | undefined
  weakReaders?: WeakReaderNode | undefined
  parent: ReaderRegistry | undefined
}
interface BrandProvider {
  __localeBrandRegistry?: ReaderRegistry
  __getLocaleBrandReaders?: () => readonly LocaleBrandReader[]
}
const apply = Reflect.apply
const defineProperty = Object.defineProperty
const WeakRefCtor: WeakRefConstructorLike | undefined =
  typeof (globalThis as {WeakRef?: unknown}).WeakRef === 'function'
    ? (globalThis as unknown as {WeakRef: WeakRefConstructorLike}).WeakRef
    : undefined
const weakRefDeref = WeakRefCtor?.prototype.deref
export const localeBrandRegistry: ReaderRegistry = {
  readers: undefined,
  weakReaders: undefined,
  parent: undefined,
}

function rootRegistry(registry: ReaderRegistry): ReaderRegistry {
  while (registry.parent) registry = registry.parent
  return registry
}

function derefWeakReader(
  ref: WeakRefLike<LocaleBrandReader>
): LocaleBrandReader | undefined {
  return weakRefDeref ? apply(weakRefDeref, ref, []) : ref.deref()
}

function forEachWeakReader(
  registry: ReaderRegistry,
  visit: (read: LocaleBrandReader) => boolean
): boolean {
  let prev: WeakReaderNode | undefined
  let node = registry.weakReaders
  while (node) {
    const read = derefWeakReader(node.read)
    if (read === undefined) {
      if (prev) prev.next = node.next
      else registry.weakReaders = node.next
      node = node.next
      continue
    }
    if (visit(read)) return true
    prev = node
    node = node.next
  }
  return false
}

function addStrongLocaleBrandReader(read: LocaleBrandReader): void {
  const registry = rootRegistry(localeBrandRegistry)
  for (let node = registry.readers; node; node = node.next)
    if (node.read === read) return
  registry.readers = {read, next: registry.readers}
}

export function addLocaleBrandReader(read: LocaleBrandReader): void {
  if (typeof read !== 'function')
    throw new TypeErrorConstructor('Locale brand reader must be callable')
  const registry = rootRegistry(localeBrandRegistry)
  if (WeakRefCtor && 'weakReaders' in registry) {
    if (forEachWeakReader(registry, existing => existing === read)) return
    for (let node = registry.readers; node; node = node.next)
      if (node.read === read) return
    registry.weakReaders = {
      read: new WeakRefCtor(read),
      next: registry.weakReaders,
    }
    return
  }
  addStrongLocaleBrandReader(read)
}

// Joining roots keeps saved constructors and canonicalizers aware of later bundles.
export function connectLocaleBrandReaders(other: ReaderRegistry): void {
  const ownRoot = rootRegistry(localeBrandRegistry)
  const otherRoot = rootRegistry(other)
  if (ownRoot === otherRoot) return
  const readers = ownRoot.readers
  const weakReaders = ownRoot.weakReaders
  ownRoot.parent = otherRoot
  ownRoot.readers = undefined
  ownRoot.weakReaders = undefined
  for (let node = readers; node; node = node.next)
    addStrongLocaleBrandReader(node.read)
  for (let node = weakReaders; node; node = node.next) {
    const read = derefWeakReader(node.read)
    if (read) addLocaleBrandReader(read)
  }
}

export function getLocaleBrandReaders(): readonly LocaleBrandReader[] {
  const result: LocaleBrandReader[] = []
  const registry = rootRegistry(localeBrandRegistry)
  const append = (read: LocaleBrandReader): boolean => {
    defineProperty(result, result.length, {
      value: read,
      writable: true,
      enumerable: true,
      configurable: true,
    })
    return false
  }
  forEachWeakReader(registry, append)
  for (let node = registry.readers; node; node = node.next) append(node.read)
  return result
}

export function localeString(value: unknown): string | undefined {
  if (!IsObject(value)) return undefined
  const registry = rootRegistry(localeBrandRegistry)
  let found: string | undefined
  if (
    forEachWeakReader(registry, read => {
      const tag = read(value)
      if (typeof tag === 'string') {
        found = tag
        return true
      }
      return false
    })
  ) {
    return found
  }
  for (let node = registry.readers; node; node = node.next) {
    const tag = node.read(value)
    if (typeof tag === 'string') return tag
  }
  return undefined
}

// Capture trusted realm access during setup; ordinary calls never inspect Intl.Locale.
const intl = typeof Intl === 'undefined' ? undefined : Intl
const currentCanonicalizer = intl?.getCanonicalLocales as
  | BrandProvider
  | undefined
const currentLocale = intl?.Locale as
  | (typeof Intl.Locale & BrandProvider)
  | undefined
if (currentCanonicalizer?.__localeBrandRegistry)
  connectLocaleBrandReaders(currentCanonicalizer.__localeBrandRegistry)
const snapshot = currentLocale?.__getLocaleBrandReaders
if (currentLocale?.__localeBrandRegistry) {
  connectLocaleBrandReaders(currentLocale.__localeBrandRegistry)
} else if (typeof snapshot === 'function') {
  const known = apply(
    snapshot,
    currentLocale,
    []
  ) as readonly LocaleBrandReader[]
  for (let index = 0; index < known.length; index++)
    addLocaleBrandReader(known[index])
} else {
  const nativeToString = currentLocale?.prototype.toString
  if (typeof nativeToString === 'function') {
    addStrongLocaleBrandReader(value => {
      try {
        const tag = apply(nativeToString, value, [])
        return typeof tag === 'string' ? tag : undefined
      } catch {
        return undefined
      }
    })
  }
}
