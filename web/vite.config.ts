import { defineConfig } from 'vite';

// `base` matches the GitHub Pages path: https://nichofons.github.io/brailler-sim/
export default defineConfig({
  base: '/brailler-sim/',
  build: { target: 'es2022' },
});
