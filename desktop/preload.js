const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('hexforgeDesktop', {
  isDesktop: true,
  platform: process.platform,
  openOverlay: (compId) => ipcRenderer.invoke('overlay:open', compId || null),
  closeOverlay: () => ipcRenderer.invoke('overlay:close'),
  toggleOverlay: () => ipcRenderer.invoke('overlay:toggle'),
  hideOverlay: () => ipcRenderer.invoke('overlay:hide'),
  quit: () => ipcRenderer.invoke('app:quit')
});
