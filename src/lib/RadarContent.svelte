<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  let rxRate = "0.00";
  let txRate = "0.00";
  let rxHistory: number[] = Array(20).fill(0);
  let txHistory: number[] = Array(20).fill(0);
  let interval: any;

  onMount(() => {
    interval = setInterval(async () => {
      try {
        const stats: any = await invoke('get_network_stats');
        
        // sysinfo 0.29 data.received() is bytes since last refresh.
        const rxBytes = stats.rx;
        const txBytes = stats.tx;
        
        rxRate = (rxBytes / 1024 / 1024).toFixed(2); // MB/s
        txRate = (txBytes / 1024 / 1024).toFixed(2); // MB/s
        
        rxHistory.push(rxBytes);
        txHistory.push(txBytes);
        rxHistory.shift();
        txHistory.shift();
        rxHistory = [...rxHistory];
        txHistory = [...txHistory];
      } catch (e) {
        console.error("Failed to fetch network stats", e);
      }
    }, 1000);
  });

  onDestroy(() => {
    if (interval) clearInterval(interval);
  });

  function getPath(history: number[]) {
     const max = Math.max(...history, 1024 * 1024); // at least 1MB scale
     const points = history.map((val, i) => `${i * (200 / 19)},${80 - (val / max) * 70}`).join(' L ');
     return `M 0,80 L ${points} L 200,80 Z`;
  }
</script>

<div class="content">
  <div class="radar-scan-container">
    <div class="radar-sweep"></div>
    <div class="radar-dot" style="top: 20px; left: 40px; animation-delay: 0.2s;"></div>
    <div class="radar-dot" style="top: 80px; left: 150px; animation-delay: 1.5s;"></div>
  </div>

  <div class="net-stats">
    <div class="stat-box">
      <div class="label">DOWNLINK (RX)</div>
      <div class="value cyan">{rxRate} MB/s</div>
    </div>
    <div class="stat-box">
      <div class="label">UPLINK (TX)</div>
      <div class="value magenta">{txRate} MB/s</div>
    </div>
  </div>

  <div class="chart-container">
    <svg viewBox="0 0 200 80" class="chart" preserveAspectRatio="none">
      <!-- RX Graph -->
      <path d={getPath(rxHistory)} fill="rgba(0, 243, 255, 0.2)" stroke="var(--neon-cyan)" stroke-width="1.5" />
      <!-- TX Graph -->
      <path d={getPath(txHistory)} fill="rgba(255, 0, 60, 0.2)" stroke="var(--neon-magenta)" stroke-width="1.5" style="mix-blend-mode: screen;" />
    </svg>
  </div>
</div>

<style>
  .content { padding: 10px 0; display: flex; flex-direction: column; align-items: center; }
  
  .radar-scan-container {
    position: relative;
    width: 120px;
    height: 120px;
    border-radius: 50%;
    border: 1px solid var(--hud-border);
    background: radial-gradient(circle, rgba(0,243,255,0.1) 0%, transparent 70%);
    overflow: hidden;
    margin-bottom: 20px;
  }
  .radar-scan-container::after { content: ''; position: absolute; top: 50%; left: 0; right: 0; height: 1px; background: rgba(0, 243, 255, 0.3); }
  .radar-scan-container::before { content: ''; position: absolute; left: 50%; top: 0; bottom: 0; width: 1px; background: rgba(0, 243, 255, 0.3); }
  .radar-sweep {
    position: absolute; top: 0; left: 50%; width: 50%; height: 50%;
    background: linear-gradient(45deg, rgba(0, 243, 255, 0) 0%, rgba(0, 243, 255, 0.8) 100%);
    transform-origin: bottom left;
    animation: radar-spin 2s linear infinite;
  }
  .radar-dot { position: absolute; width: 6px; height: 6px; background: var(--neon-magenta); border-radius: 50%; box-shadow: 0 0 8px var(--neon-magenta); animation: ping 2s linear infinite; }
  @keyframes radar-spin { to { transform: rotate(360deg); } }
  @keyframes ping { 0% { opacity: 1; transform: scale(1); } 50% { opacity: 0; transform: scale(2); } 100% { opacity: 0; } }

  .net-stats {
    display: flex;
    justify-content: space-between;
    width: 100%;
    margin-bottom: 15px;
  }
  
  .stat-box { text-align: center; flex: 1; }
  .label { font-size: 0.8rem; color: rgba(0, 243, 255, 0.6); }
  .value { font-family: var(--font-display); font-size: 1.2rem; font-weight: bold; }
  .cyan { color: var(--neon-cyan); text-shadow: 0 0 5px var(--neon-cyan); }
  .magenta { color: var(--neon-magenta); text-shadow: 0 0 5px var(--neon-magenta); }

  .chart-container {
    width: 100%;
    height: 80px;
    background: rgba(0, 243, 255, 0.05);
    border: 1px solid rgba(0, 243, 255, 0.2);
    position: relative;
  }
  .chart {
    width: 100%;
    height: 100%;
  }
</style>
