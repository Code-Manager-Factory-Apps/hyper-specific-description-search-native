import { spawnSync } from 'node:child_process'
import { accessSync, constants } from 'node:fs'

// Shared Rust installations may expose a read-only Cargo home. Let Cargo
// use its per-user default while keeping the installed toolchain on PATH.
if (process.env.CARGO_HOME) {
  try {
    accessSync(process.env.CARGO_HOME, constants.W_OK)
  } catch (error) {
    if (['EACCES', 'EROFS', 'EPERM'].includes(error.code)) {
      delete process.env.CARGO_HOME
    } else if (error.code !== 'ENOENT') {
      throw error
    }
  }
}

const [command, ...args] = process.argv.slice(2)
if (command === 'cargo') {
  const result = spawnSync('cargo', args, { cwd: 'src-tauri', stdio: 'inherit' })
  if (result.error) throw result.error
  process.exitCode = result.status ?? 1
} else {
  process.argv.splice(2, 1)
  await import('@tauri-apps/cli/tauri.js')
}
