import { build } from 'esbuild';
import { execFileSync } from 'node:child_process';
await build({ entryPoints: ['resources/js/april.js'], outfile: 'dist/april.js', bundle: true, minify: true, platform: 'browser' });
execFileSync('node_modules/.bin/tailwindcss', ['-i', 'resources/april.css', '-o', 'dist/april.css', '--minify'], { stdio: 'inherit' });
