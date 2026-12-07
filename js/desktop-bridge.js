/* Optional bridge for the Tauri (Rust) desktop shell. */
(function () {
  if (window.hexforgeDesktop) return;
  const tauri = window.__TAURI__;
  if (!tauri || !tauri.core || typeof tauri.core.invoke !== 'function') return;

  window.hexforgeDesktop = {
    isDesktop: true,
    platform: 'tauri',
    openOverlay: (compId) => tauri.core.invoke('open_overlay', { compId: compId || null }),
    closeOverlay: () => tauri.core.invoke('close_overlay'),
    toggleOverlay: () => tauri.core.invoke('toggle_overlay'),
    hideOverlay: () => tauri.core.invoke('hide_overlay'),
    quit: () => tauri.core.invoke('quit_app')
  };
})();
