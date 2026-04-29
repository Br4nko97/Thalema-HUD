import { WebviewWindow } from '@tauri-apps/api/webviewWindow';
import { writable } from 'svelte/store';
import { emit } from '@tauri-apps/api/event';

export const activePanelsCount = writable(0);

const openWindows: Record<string, WebviewWindow> = {};

export async function togglePanel(id: string, title: string, angleDegrees: number) {
  if (openWindows[id]) {
    // Instruct the panel to close gracefully with its CSS animation.
    // When it finishes and destroys itself, the 'tauri://destroyed' event will trigger.
    await emit(`close-panel-${id}`);
    return;
  }

  // Calculate position on a circle around the main window
  const centerX = window.screenX + (window.outerWidth / 2);
  const centerY = window.screenY + (window.outerHeight / 2);
  
  const R = 520; // Radius of the circle
  const rad = (angleDegrees * Math.PI) / 180;
  
  const panelWidth = 350;
  const panelHeight = 450;
  
  // Center of the new panel
  const targetCX = centerX + R * Math.cos(rad);
  const targetCY = centerY + R * Math.sin(rad);
  
  // Top-left of the new panel
  let targetX = Math.floor(targetCX - panelWidth / 2);
  let targetY = Math.floor(targetCY - panelHeight / 2);
  
  // Prevent spawning off-screen
  targetX = Math.max(10, Math.min(targetX, window.screen.width - panelWidth - 10));
  targetY = Math.max(10, Math.min(targetY, window.screen.height - panelHeight - 10));

  // Determine closest corner based on angle to make it emerge from the core
  let origin = 'center';
  if (angleDegrees === -135) origin = 'bottom right';
  else if (angleDegrees === -45) origin = 'bottom left';
  else if (angleDegrees === 135) origin = 'top right';
  else if (angleDegrees === 45) origin = 'top left';

  const win = new WebviewWindow(id, {
    url: `/?panel=${id}&origin=${encodeURIComponent(origin)}`,
    title: title,
    transparent: true,
    decorations: false,
    alwaysOnTop: true,
    shadow: false,
    width: panelWidth,
    height: panelHeight,
    x: targetX,
    y: targetY,
    resizable: false,
    skipTaskbar: true
  });
  
  openWindows[id] = win;
  activePanelsCount.update(n => n + 1);
  
  win.once('tauri://destroyed', () => {
    if (openWindows[id]) {
      delete openWindows[id];
      activePanelsCount.update(n => Math.max(0, n - 1));
    }
  });
  
  win.once('tauri://error', function (e) {
    console.error('Window creation error:', e);
  });
}
