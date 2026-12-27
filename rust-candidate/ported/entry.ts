import './preload-bridge';

const APP_TITLE = 'DemoStrike';

function enforceDemoStrikeTitle() {
  if (document.title !== APP_TITLE) {
    document.title = APP_TITLE;
  }
}

enforceDemoStrikeTitle();

// Guard against upstream renderer.tsx resetting document.title to legacy CSDM branding.
if (typeof MutationObserver !== 'undefined') {
  const titleEl = document.querySelector('title');
  if (titleEl) {
    new MutationObserver(enforceDemoStrikeTitle).observe(titleEl, {
      childList: true,
      characterData: true,
      subtree: true,
    });
  }
}

// Import after installing the native bridge. The original renderer reads
// window.csdm before it creates React's root.
void import('../upstream/cs-demo-manager/src/ui/renderer').then(() => {
  enforceDemoStrikeTitle();
});
