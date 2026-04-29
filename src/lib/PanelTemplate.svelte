<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';

  export let title = "PANEL";
  
  let visible = false;
  let origin = "center";
  
  // To achieve the "liquid/Genie" effect, we morph the clip-path into a single point.
  let clipClosed = 'polygon(50% 50%, 50% 50%, 50% 50%, 50% 50%, 50% 50%, 50% 50%)';
  const clipOpen = 'polygon(0% 0%, calc(100% - 20px) 0%, 100% 20px, 100% 100%, 20px 100%, 0% calc(100% - 20px))';
  
  onMount(() => {
    // Read origin from URL to set transform origin and clip point
    const urlParams = new URLSearchParams(window.location.search);
    const panelId = urlParams.get('panel');
    
    if (urlParams.has('origin')) {
      origin = urlParams.get('origin') as string;
      if (origin === 'bottom right') clipClosed = 'polygon(100% 100%, 100% 100%, 100% 100%, 100% 100%, 100% 100%, 100% 100%)';
      else if (origin === 'bottom left') clipClosed = 'polygon(0% 100%, 0% 100%, 0% 100%, 0% 100%, 0% 100%, 0% 100%)';
      else if (origin === 'top right') clipClosed = 'polygon(100% 0%, 100% 0%, 100% 0%, 100% 0%, 100% 0%, 100% 0%)';
      else if (origin === 'top left') clipClosed = 'polygon(0% 0%, 0% 0%, 0% 0%, 0% 0%, 0% 0%, 0% 0%)';
    }
    
    let unlisten: any;
    if (panelId) {
      listen(`close-panel-${panelId}`, () => {
        closeWindow();
      }).then(f => unlisten = f);
    }
    
    // Delay to trigger CSS transition
    setTimeout(() => visible = true, 50);
    
    return () => {
      if (unlisten) unlisten();
    };
  });

  function closeWindow() {
    visible = false;
    // Wait for the suck-in animation to finish before destroying OS window
    setTimeout(() => {
      getCurrentWindow().close();
    }, 600); // 600ms to match the fluid transition
  }
</script>

<main class="panel-window {visible ? 'open' : ''}" style="transform-origin: {origin}; --clip-closed: {clipClosed}; --clip-open: {clipOpen};">
  <div class="scanlines"></div>
  <div class="hex-grid"></div>
  <div class="panel-header" data-tauri-drag-region>
    <div class="title" data-tauri-drag-region>{title}</div>
    <button class="close-btn" on:click={closeWindow}>✕</button>
  </div>
  
  <div class="panel-content">
    <slot />
  </div>
</main>

<style>
  main {
    width: 100vw;
    height: 100vh;
    padding: 15px;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .panel-window {
    position: relative;
    background: var(--hud-bg);
    border-top: 3px solid var(--neon-cyan);
    border-bottom: 3px solid var(--hud-border);
    border-left: 1px solid var(--hud-border);
    border-right: 1px solid var(--hud-border);
    backdrop-filter: blur(10px);
    color: var(--neon-cyan);
    
    /* LIQUID GENIE ANIMATION START STATE */
    clip-path: var(--clip-closed);
    transform: scale(0.05); /* Shrink heavily but not 0 to allow morphing calculation */
    opacity: 0;
    
    /* Easing optimized for liquid funneling */
    transition: 
      transform 0.6s cubic-bezier(0.5, 0, 0.1, 1), 
      clip-path 0.6s cubic-bezier(0.5, 0, 0.1, 1), 
      opacity 0.4s ease-in-out;
  }

  .panel-window.open {
    /* LIQUID GENIE ANIMATION END STATE */
    clip-path: var(--clip-open);
    transform: scale(1);
    opacity: 1;
  }

  .panel-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding-bottom: 10px;
    margin-bottom: 15px;
    border-bottom: 1px solid rgba(0, 255, 255, 0.3);
    cursor: grab;
  }

  .panel-header:active {
    cursor: grabbing;
  }

  .title {
    font-family: 'Orbitron', sans-serif;
    font-size: 1.1rem;
    font-weight: 700;
    letter-spacing: 2px;
    text-shadow: 0 0 8px #00ffff;
    pointer-events: none; /* Let drag-region work flawlessly */
  }

  .close-btn {
    background: transparent;
    border: none;
    color: #ff00ff;
    font-size: 1.2rem;
    cursor: pointer;
    transition: all 0.2s;
    text-shadow: 0 0 5px #ff00ff;
  }

  .close-btn:hover {
    color: #fff;
    text-shadow: 0 0 10px #ff00ff, 0 0 20px #ff00ff;
    transform: scale(1.2);
  }

  .panel-content {
    flex: 1;
    overflow-y: auto;
    overflow-x: hidden;
  }

  .panel-content::-webkit-scrollbar {
    width: 4px;
  }
  .panel-content::-webkit-scrollbar-thumb {
    background: rgba(0, 255, 255, 0.5);
  }
</style>
