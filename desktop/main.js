const { app, BrowserWindow, ipcMain, globalShortcut, screen } = require('electron');
const path = require('path');
const { pathToFileURL } = require('url');

const ROOT = path.join(__dirname, '..');
const ENTRY_URL = pathToFileURL(path.join(ROOT, 'index.html')).href;
const PRELOAD = path.join(__dirname, 'preload.js');
const OVERLAY_ONLY = process.argv.includes('--overlay');

let mainWindow = null;
let overlayWindow = null;

function overlayUrl(compId) {
  const hash = compId
    ? `#/overlay/${encodeURIComponent(compId)}?obs=1&desktop=1`
    : '#/overlay?obs=1&desktop=1';
  return ENTRY_URL + hash;
}

function createMainWindow() {
  mainWindow = new BrowserWindow({
    width: 1380,
    height: 940,
    minWidth: 980,
    minHeight: 680,
    title: 'Hexforge',
    backgroundColor: '#070a12',
    autoHideMenuBar: true,
    webPreferences: {
      preload: PRELOAD,
      contextIsolation: true,
      nodeIntegration: false
    }
  });

  mainWindow.loadURL(ENTRY_URL);
  mainWindow.on('closed', () => {
    mainWindow = null;
    if (overlayWindow && !overlayWindow.isDestroyed()) overlayWindow.close();
  });
}

function createOverlayWindow(compId) {
  if (overlayWindow && !overlayWindow.isDestroyed()) {
    overlayWindow.loadURL(overlayUrl(compId));
    overlayWindow.show();
    overlayWindow.focus();
    overlayWindow.setAlwaysOnTop(true, 'screen-saver');
    return overlayWindow;
  }

  const workArea = screen.getPrimaryDisplay().workArea;
  overlayWindow = new BrowserWindow({
    width: 360,
    height: 275,
    x: workArea.x + 24,
    y: workArea.y + 24,
    frame: false,
    transparent: true,
    backgroundColor: '#00000000',
    resizable: true,
    movable: true,
    minimizable: false,
    maximizable: false,
    fullscreenable: false,
    skipTaskbar: true,
    alwaysOnTop: true,
    hasShadow: false,
    show: false,
    webPreferences: {
      preload: PRELOAD,
      contextIsolation: true,
      nodeIntegration: false,
      backgroundThrottling: false
    }
  });

  overlayWindow.setMenuBarVisibility(false);
  overlayWindow.setAlwaysOnTop(true, 'screen-saver');
  overlayWindow.setVisibleOnAllWorkspaces(true, { visibleOnFullScreen: true });
  overlayWindow.loadURL(overlayUrl(compId));

  overlayWindow.once('ready-to-show', () => {
    overlayWindow.show();
    overlayWindow.focus();
    overlayWindow.setAlwaysOnTop(true, 'screen-saver');
  });

  overlayWindow.on('closed', () => {
    overlayWindow = null;
    if (OVERLAY_ONLY) app.quit();
  });

  return overlayWindow;
}

function toggleOverlay() {
  if (!overlayWindow || overlayWindow.isDestroyed()) {
    createOverlayWindow(null);
    return;
  }
  if (overlayWindow.isVisible()) overlayWindow.hide();
  else {
    overlayWindow.show();
    overlayWindow.focus();
    overlayWindow.setAlwaysOnTop(true, 'screen-saver');
  }
}

const gotLock = app.requestSingleInstanceLock();
if (!gotLock) {
  app.quit();
} else {
  app.on('second-instance', () => {
    if (mainWindow && !mainWindow.isDestroyed()) {
      if (mainWindow.isMinimized()) mainWindow.restore();
      mainWindow.show();
      mainWindow.focus();
    } else if (overlayWindow && !overlayWindow.isDestroyed()) {
      overlayWindow.show();
      overlayWindow.focus();
    }
  });

  app.whenReady().then(() => {
    if (OVERLAY_ONLY) {
      createOverlayWindow(null);
    } else {
      createMainWindow();
    }

    ipcMain.handle('overlay:open', (event, compId) => {
      createOverlayWindow(compId);
      return true;
    });
    ipcMain.handle('overlay:close', () => {
      if (overlayWindow && !overlayWindow.isDestroyed()) overlayWindow.close();
      return true;
    });
    ipcMain.handle('overlay:hide', () => {
      if (overlayWindow && !overlayWindow.isDestroyed()) overlayWindow.hide();
      return true;
    });
    ipcMain.handle('overlay:toggle', () => {
      toggleOverlay();
      return true;
    });
    ipcMain.handle('app:quit', () => {
      app.quit();
      return true;
    });

    globalShortcut.register('Control+Shift+H', toggleOverlay);
    globalShortcut.register('Control+Shift+O', () => createOverlayWindow(null));
  });
}

app.on('will-quit', () => {
  globalShortcut.unregisterAll();
});

app.on('window-all-closed', () => {
  app.quit();
});
