import fs from 'node:fs';
import path from 'node:path';

const folders = ['profiles', 'themes', 'shared/schemas'];
let errors = 0;

function walk(dir) {
  if (!fs.existsSync(dir)) return;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) walk(full);
    else if (entry.name.endsWith('.json')) {
      try {
        const parsed = JSON.parse(fs.readFileSync(full, 'utf8'));
        if (dir.startsWith('profiles') && (!parsed.profile_id || !parsed.modes?.length)) {
          console.error(`Invalid profile missing profile_id or modes: ${full}`);
          errors += 1;
        }
        if (dir.startsWith('themes') && (!parsed.theme_id || !parsed.palette)) {
          console.error(`Invalid theme missing theme_id or palette: ${full}`);
          errors += 1;
        }
      } catch (err) {
        console.error(`Malformed JSON in ${full}: ${err.message}`);
        errors += 1;
      }
    }
  }
}

for (const folder of folders) walk(folder);
if (errors > 0) process.exit(1);
console.log('All Veyra JSON schemas, profiles, and themes are valid.');
