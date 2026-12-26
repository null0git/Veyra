import fs from 'node:fs';
import path from 'node:path';

/**
 * Veyra Icon Pipeline
 * Run with optional 'sharp' installed: node scripts/generate-icons.mjs
 * Outputs Android mipmap PNG sizes and Tauri desktop icon sizes.
 */
const MASTER_SVG = path.resolve('assets/icon/veyra-icon.svg');
const TARGETS = [
  { out: 'desktop/src-tauri/icons/32x32.png', size: 32 },
  { out: 'desktop/src-tauri/icons/128x128.png', size: 128 },
  { out: 'desktop/src-tauri/icons/icon.png', size: 512 },
  { out: 'android/app/src/main/res/mipmap-mdpi/ic_launcher.png', size: 48 },
  { out: 'android/app/src/main/res/mipmap-hdpi/ic_launcher.png', size: 72 },
  { out: 'android/app/src/main/res/mipmap-xhdpi/ic_launcher.png', size: 96 },
  { out: 'android/app/src/main/res/mipmap-xxhdpi/ic_launcher.png', size: 144 },
  { out: 'android/app/src/main/res/mipmap-xxxhdpi/ic_launcher.png', size: 192 },
];

if (!fs.existsSync(MASTER_SVG)) {
  console.error('Master SVG not found:', MASTER_SVG);
  process.exit(1);
}

console.log('Veyra icon master verified:', MASTER_SVG);
try {
  const { default: sharp } = await import('sharp');
  for (const target of TARGETS) {
    fs.mkdirSync(path.dirname(target.out), { recursive: true });
    await sharp(MASTER_SVG).resize(target.size, target.size).png().toFile(target.out);
    console.log('Generated', target.out);
  }
} catch {
  console.log('Install sharp ("npm i -D sharp") to rasterize PNG targets:');
  for (const target of TARGETS) console.log(' -', target.out, `(${target.size}x${target.size})`);
}
