import assert from 'node:assert/strict'
import { readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'
import test from 'node:test'
import { fileURLToPath } from 'node:url'

const candidate = fileURLToPath(new URL('../rust-candidate/', import.meta.url))
const source = join(candidate, 'src-tauri', 'src')
const read = (name) => readFileSync(join(source, name), 'utf8')
const registered = read('lib.rs').match(/tauri::generate_handler!\[([\s\S]*?)\]/)[1]
  .split(',').map((s) => s.trim().split('::').at(-1)).filter(Boolean)
const contract = read('ipc-contract.ts')
const calls = [...contract.matchAll(/^  (\w+): Call<(.+)>$/gm)]
const camelCase = (s) => s.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase())

test('the TypeScript contract covers exactly the registered desktop commands', () => {
  assert.equal(new Set(registered).size, registered.length)
  assert.deepEqual(calls.map(([, name]) => name).sort(), [...registered].sort())
})

test('outer payload names and optional arguments match the Rust command signatures', () => {
  const handlers = readdirSync(source).filter((name) => name.endsWith('.rs')).map(read).join('\n')
  for (const [, name, call] of calls) {
    const signature = handlers.match(new RegExp('fn ' + name + '\\(([\\s\\S]*?)\\) ->'))
    assert.ok(signature, name)
    const args = [...signature[1].matchAll(/(\w+):\s*([^,\n]+)/g)]
      .filter(([, key]) => !['app', 'window', 'queue', 'state'].includes(key))
      .map(([, key, type]) => camelCase(key) + (type.startsWith('Option<') ? '?' : ''))
    if (name === 'csdm_request') {
      assert.deepEqual(args, ['name', 'payload?', 'libraryPath?'])
      assert.equal(call, 'BridgeArgs, BridgeReply')
      continue
    }
    const documented = [...call.matchAll(/\b(\w+\??): /g)].map(([, key]) => key)
    assert.deepEqual(documented, args, name)
  }
})

test('every literal invoke in the ported renderer has a desktop handler', () => {
  const renderer = join(candidate, 'ported')
  const commands = new Set()
  for (const file of readdirSync(renderer).filter((name) => /\.tsx?$/.test(name))) {
    const content = readFileSync(join(renderer, file), 'utf8')
    for (const [, name] of content.matchAll(/\binvoke(?:<[^;\n]*?>)?\(\s*['"](\w+)['"]/g)) {
      assert.ok(registered.includes(name), file + ' invokes unregistered ' + name)
      commands.add(name)
    }
  }
  assert.ok(commands.has('csdm_fetch_match_by_checksum'))
  assert.ok(commands.has('csdm_enqueue_demo'))
})
