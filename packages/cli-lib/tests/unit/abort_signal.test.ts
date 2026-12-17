import {describe, it, expect} from 'vitest'
import {extract} from '#packages/cli-lib/extract'
import {compile} from '#packages/cli-lib/compile'
import compileFolder from '#packages/cli-lib/compile_folder'

describe('AbortSignal support', () => {
  describe('extract()', () => {
    it('rejects when signal is already aborted (throws: true)', async () => {
      const controller = new AbortController()
      controller.abort()
      await expect(
        extract(['nonexistent.ts'], {throws: true, signal: controller.signal})
      ).rejects.toThrow(/abort/i)
    })

    it('rejects when signal is already aborted (throws: false)', async () => {
      const controller = new AbortController()
      controller.abort()
      await expect(
        extract(['nonexistent.ts'], {throws: false, signal: controller.signal})
      ).rejects.toThrow(/abort/i)
    })
  })

  describe('compile()', () => {
    it('rejects when signal is already aborted', async () => {
      const controller = new AbortController()
      controller.abort()
      await expect(
        compile(['nonexistent.json'], {signal: controller.signal})
      ).rejects.toThrow()
    })
  })

  describe('compileFolder()', () => {
    it('rejects when signal is already aborted', async () => {
      const controller = new AbortController()
      controller.abort()
      await expect(
        compileFolder(['nonexistent.json'], '/tmp/out', {
          signal: controller.signal,
        })
      ).rejects.toThrow()
    })
  })
})
