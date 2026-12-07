// Standalone entry point for the GitHub Pages demo.
import { mount } from './demo';

const root = document.getElementById('demo');
if (root) void mount(root);
