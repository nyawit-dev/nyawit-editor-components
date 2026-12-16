import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const __dirname = path.dirname(fileURLToPath(import.meta.url))
const srcDir = path.resolve(__dirname, '../../docs/previews')
const destDir = path.resolve(__dirname, '../public/previews')

fs.mkdirSync(destDir, { recursive: true })

for (const existing of fs.readdirSync(destDir)) {
  if (existing.endsWith('.png') || existing.endsWith('.svg')) {
    fs.unlinkSync(path.join(destDir, existing))
  }
}

const files = fs.readdirSync(srcDir).filter((f) => f.endsWith('.png'))
for (const file of files) {
  fs.copyFileSync(path.join(srcDir, file), path.join(destDir, file))
}

console.log(`Synced ${files.length} preview PNG files into website/public/previews/`)
