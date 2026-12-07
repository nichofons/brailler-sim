// The demo UI, written once and used by both the GitHub Pages demo and the
// personal site. Framework-free; styled with the host page's CSS variables
// (--border, --card, --accent, --fg, --muted) with fallbacks.
//
// TODO(milestone 4): load the wasm Simulator from ./pkg, render the cell and text.
// TODO(milestone 8): oscilloscope canvas, controls, on-screen multi-touch keys.

/** Keyboard code -> simulator key code (1–6 dots, 7 space, 8 backspace, 9 line feed). */
export const KEY_MAP: Record<string, number> = {
  KeyF: 1,
  KeyD: 2,
  KeyS: 3,
  KeyJ: 4,
  KeyK: 5,
  KeyL: 6,
  Space: 7,
  Backspace: 8,
  Enter: 9,
};

export interface MountOptions {
  /** PRNG seed for the sensor noise. */
  seed?: number;
}

export async function mount(root: HTMLElement, _opts: MountOptions = {}): Promise<void> {
  root.classList.add('brailler-demo');
  root.textContent = 'Simulator coming soon.';
}
