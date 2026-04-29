<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { togglePanel, activePanelsCount } from '$lib/windows';

  let globeContainer: HTMLDivElement;
  let isBooting = true;
  let bootMessages: string[] = [];
  
  // Preload globe module to eliminate delay
  const GlobePromise = import('globe.gl');
  
  const fullBootSequence = [
    "[SYS] INITIALIZING CORE...",
    "[NET] SECURE UPLINK ESTABLISHED...",
    "WELCOME BACK, COMMANDER."
  ];

  const placesData = [
    { lat: 40.7128, lng: -74.0060, name: "NEW YORK", news: "ANOMALY DETECTED" },
    { lat: 51.5074, lng: -0.1278, name: "LONDON", news: "SYSTEM HACK ATTEMPT" },
    { lat: 35.6895, lng: 139.6917, name: "TOKYO", news: "ENERGY SPIKE" },
    { lat: 41.9028, lng: 12.4964, name: "ROME", news: "ALL CLEAR" },
    { lat: -33.8688, lng: 151.2093, name: "SYDNEY", news: "UFO SIGHTING" }
  ];

  const arcsData = Array.from({ length: 25 }).map(() => ({
    startLat: (Math.random() - 0.5) * 180,
    startLng: (Math.random() - 0.5) * 360,
    endLat: (Math.random() - 0.5) * 180,
    endLng: (Math.random() - 0.5) * 360,
    color: ['#00ffff', '#0088ff', '#ff00ff'][Math.floor(Math.random() * 3)]
  }));

  let currentTime = "00:00:00";
  let clockInterval: any;

  $: isShrunk = $activePanelsCount > 0;

  onMount(async () => {
    clockInterval = setInterval(() => {
      const now = new Date();
      currentTime = now.toLocaleTimeString('en-US', { hour12: false });
    }, 1000);

    // 1. Boot Sequence Animation
    for (const msg of fullBootSequence) {
      bootMessages = [...bootMessages, msg];
      await new Promise(r => setTimeout(r, 300 + Math.random() * 200));
    }
    
    await new Promise(r => setTimeout(r, 400));
    isBooting = false;
    
    await tick();

    // 2. Initialize Globe
    if (globeContainer) {
      const GlobeModule = await GlobePromise;
      const Globe = GlobeModule.default;
      
      const myGlobe = Globe()(globeContainer)
        .globeImageUrl('https://unpkg.com/three-globe/example/img/earth-dark.jpg')
        .bumpImageUrl('https://unpkg.com/three-globe/example/img/earth-topology.png')
        .backgroundColor('rgba(0,0,0,0)')
        .arcsData(arcsData)
        .arcColor('color')
        .arcDashLength(0.2) // Thin sleek lines
        .arcDashGap(1)
        .arcDashInitialGap(() => Math.random() * 5)
        .arcDashAnimateTime(1500)
        .arcStroke(0.4) // professional thin lines
        .atmosphereColor('#00aaff')
        .atmosphereAltitude(0.15)
        .htmlElementsData(placesData)
        .htmlElement(d => {
          const el = document.createElement('div');
          el.innerHTML = `
            <div class="marker-box">
              <div class="marker-title">${d.name}</div>
              <div class="marker-news">${d.news}</div>
            </div>
          `;
          return el;
        });
        
      myGlobe.controls().autoRotate = true;
      myGlobe.controls().autoRotateSpeed = 1.0;
      myGlobe.controls().enableZoom = false; // Prevents scrolling wheel from zooming
      myGlobe.controls().enablePan = false; 

      // Resize
      myGlobe.width(600).height(600);
    }
    
    return () => clearInterval(clockInterval);
  });
</script>

{#if isBooting}
  <main class="boot-screen" data-tauri-drag-region>
    <div class="scanlines"></div>
    <div class="terminal">
      {#each bootMessages as msg}
        <p class="typewriter">{msg}</p>
      {/each}
      <div class="cursor"></div>
    </div>
  </main>
{:else}
  <main class="core-ui {isShrunk ? 'shrunk' : ''}">
    <div class="drag-handle" data-tauri-drag-region>
      <span data-tauri-drag-region class="clock-text">{currentTime}</span>
    </div>

    <div class="globe-container">
      <div class="globe-wrapper" bind:this={globeContainer}></div>
      
      <!-- Spawning Nodes - Angles forming a clean circle around the globe -->
      <button class="node btn-quantum" on:click={() => togglePanel('quantum', 'QUANTUM CPU', -135)}>
        <div class="node-ring"></div>
        <span>QUANTUM</span>
      </button>
      <button class="node btn-radar" on:click={() => togglePanel('radar', 'ENERGY RADAR', -45)}>
        <div class="node-ring"></div>
        <span>RADAR</span>
      </button>
      <button class="node btn-threat" on:click={() => togglePanel('threat', 'THREAT LEVEL', 135)}>
        <div class="node-ring"></div>
        <span>THREAT</span>
      </button>
      <button class="node btn-uplink" on:click={() => togglePanel('uplink', 'ORBITAL UPLINK', 45)}>
        <div class="node-ring"></div>
        <span>UPLINK</span>
      </button>
    </div>
  </main>
{/if}

<style>
  main {
    width: 100vw;
    height: 100vh;
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    overflow: hidden;
    position: relative;
  }

  .boot-screen {
    background: rgba(0, 5, 10, 0.9);
    align-items: flex-start;
    padding: 50px;
  }

  .terminal {
    font-family: 'Orbitron', monospace;
    font-size: 1.2rem;
    color: var(--neon-cyan);
    line-height: 1.8;
    text-shadow: 0 0 5px var(--neon-cyan);
  }

  .typewriter { margin: 0; animation: fadeIn 0.1s forwards; }
  .cursor { display: inline-block; width: 12px; height: 24px; background-color: var(--neon-cyan); animation: blink 1s infinite; margin-top: 10px; }
  @keyframes blink { 0%, 100% { opacity: 1; } 50% { opacity: 0; } }
  @keyframes fadeIn { to { opacity: 1; } }

  .core-ui {
    animation: coreFadeIn 1.0s ease-out;
    transition: transform 0.8s cubic-bezier(0.25, 1, 0.5, 1);
    transform: scale(1);
  }
  
  .core-ui.shrunk {
    transform: scale(0.65);
  }

  @keyframes coreFadeIn {
    from { opacity: 0; transform: scale(0.8); }
    to { opacity: 1; transform: scale(1); }
  }

  .drag-handle {
    position: absolute;
    top: 20px;
    left: 50%;
    transform: translateX(-50%);
    background: transparent;
    border: none;
    cursor: grab;
    z-index: 100;
  }
  .drag-handle:active { cursor: grabbing; }
  
  .clock-text {
    font-family: 'Orbitron', monospace;
    font-size: 2.5rem;
    font-weight: 700;
    color: var(--neon-cyan);
    text-shadow: 0 0 15px rgba(0, 243, 255, 0.8), 0 0 30px rgba(0, 243, 255, 0.4);
    letter-spacing: 4px;
    pointer-events: none;
  }

  .globe-container {
    position: relative;
    width: 600px;
    height: 600px;
  }

  .globe-wrapper {
    width: 100%;
    height: 100%;
    cursor: pointer;
  }

  /* Nodes */
  .node {
    position: absolute;
    background: transparent;
    border: none;
    color: #00ffff;
    font-family: 'Orbitron', sans-serif;
    font-size: 0.9rem;
    font-weight: bold;
    letter-spacing: 1px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    cursor: pointer;
    transition: all 0.3s;
    z-index: 50;
  }
  .node:hover {
    transform: scale(1.1);
    text-shadow: 0 0 10px #00ffff;
  }

  .node-ring {
    width: 40px;
    height: 40px;
    border: 2px solid rgba(0, 255, 255, 0.4);
    border-radius: 50%;
    position: relative;
    display: flex;
    justify-content: center;
    align-items: center;
  }
  .node-ring::after {
    content: '';
    width: 20px;
    height: 20px;
    background: rgba(0, 255, 255, 0.2);
    border-radius: 50%;
    box-shadow: 0 0 10px #00ffff;
  }
  .node:hover .node-ring {
    border-color: #00ffff;
    box-shadow: 0 0 15px rgba(0, 255, 255, 0.5), inset 0 0 10px rgba(0, 255, 255, 0.3);
  }
  .node:hover .node-ring::after {
    background: #00ffff;
  }

  .btn-quantum { top: 15%; left: 5%; }
  .btn-radar { top: 15%; right: 5%; }
  .btn-threat { bottom: 15%; left: 5%; }
  .btn-uplink { bottom: 15%; right: 5%; }

  :global(.marker-box) {
    background: rgba(0, 15, 30, 0.85);
    border: 1px solid rgba(0, 255, 255, 0.6);
    color: #00ffff;
    padding: 6px 12px;
    border-radius: 4px;
    font-family: 'Rajdhani', sans-serif;
    font-size: 13px;
    white-space: nowrap;
    box-shadow: 0 0 15px rgba(0, 255, 255, 0.3);
    backdrop-filter: blur(4px);
    transform: translate(-50%, -50%);
    pointer-events: none;
    text-transform: uppercase;
    letter-spacing: 1px;
    transition: all 0.3s;
  }
  :global(.marker-title) {
    font-weight: 700;
    border-bottom: 1px solid rgba(0, 255, 255, 0.4);
    margin-bottom: 4px;
    padding-bottom: 2px;
  }
  :global(.marker-news) {
    color: #ff00ff;
    font-weight: 500;
    text-shadow: 0 0 5px rgba(255, 0, 255, 0.5);
  }
</style>
