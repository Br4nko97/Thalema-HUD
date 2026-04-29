<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  let cpuUsage = 0;
  let memUsage = 0;
  let memUsedGb = "0.0";
  let memTotalGb = "0.0";
  let cpuCores: number[] = [];
  let uptime = 0;
  let interval: any;

  onMount(() => {
    interval = setInterval(async () => {
      try {
        const stats: any = await invoke('get_system_stats');
        cpuUsage = stats.cpu_usage;
        memUsage = (stats.mem_used / stats.mem_total) * 100;
        memUsedGb = (stats.mem_used / 1024 / 1024 / 1024).toFixed(1);
        memTotalGb = (stats.mem_total / 1024 / 1024 / 1024).toFixed(1);
        cpuCores = stats.cpu_cores;
        uptime = stats.uptime;
      } catch (e) {
        console.error("Failed to fetch system stats", e);
      }
    }, 1000);
  });

  onDestroy(() => {
    if (interval) clearInterval(interval);
  });

  function formatUptime(seconds: number) {
    const h = Math.floor(seconds / 3600);
    const m = Math.floor((seconds % 3600) / 60);
    const s = seconds % 60;
    return `${h.toString().padStart(2, '0')}:${m.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}`;
  }
</script>

<div class="content">
  <div class="stat-row">
    <span>CORE LOAD</span>
    <span class="cyan">{cpuUsage.toFixed(1)}%</span>
  </div>
  <div class="progress-bar-container">
    <div class="progress-bar bg-cyan" style="width: {cpuUsage}%"></div>
  </div>

  <div class="stat-row">
    <span>MEMORY ALLOC ({memUsedGb}GB / {memTotalGb}GB)</span>
    <span class="cyan">{memUsage.toFixed(1)}%</span>
  </div>
  <div class="progress-bar-container">
    <div class="progress-bar bg-cyan" style="width: {memUsage}%"></div>
  </div>
  
  <div class="stat-row mt-4">
    <span>SYSTEM UPTIME</span>
    <span class="cyan">{formatUptime(uptime)}</span>
  </div>

  <div class="cores-grid mt-4">
    {#each cpuCores as core, i}
      <div class="core-box">
        <div class="core-label">C{i}</div>
        <div class="core-bar-wrapper">
          <div class="core-bar" style="height: {core}%"></div>
        </div>
      </div>
    {/each}
  </div>
</div>

<style>
  .content { padding: 5px 0; }
  .stat-row { display: flex; justify-content: space-between; margin-bottom: 5px; font-weight: 600; font-size: 1.1rem; }
  .cyan { color: var(--neon-cyan); text-shadow: 0 0 5px var(--neon-cyan); }
  
  .progress-bar-container { width: 100%; height: 6px; background: rgba(0, 243, 255, 0.1); margin-bottom: 15px; border-radius: 2px; overflow: hidden; }
  .progress-bar { height: 100%; transition: width 0.3s ease-out; }
  .bg-cyan { background: var(--neon-cyan); box-shadow: 0 0 8px var(--neon-cyan); }
  
  .mt-4 { margin-top: 20px; }
  
  .cores-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  
  .core-box {
    width: 25px;
    display: flex;
    flex-direction: column;
    align-items: center;
    font-size: 0.7rem;
    color: rgba(0, 243, 255, 0.7);
  }
  
  .core-bar-wrapper {
    width: 10px;
    height: 40px;
    background: rgba(0, 243, 255, 0.1);
    display: flex;
    align-items: flex-end;
    margin-top: 4px;
    border: 1px solid rgba(0, 243, 255, 0.2);
  }
  
  .core-bar {
    width: 100%;
    background: var(--neon-cyan);
    transition: height 0.3s ease-out;
  }
</style>
