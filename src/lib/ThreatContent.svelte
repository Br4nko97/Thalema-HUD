<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  let processes: any[] = [];
  let threatLevel = 'LOW';
  let interval: any;

  onMount(() => {
    interval = setInterval(async () => {
      try {
        processes = await invoke('get_top_processes');
        
        // Calculate Threat based on max CPU of a single process
        const maxCpu = processes.length > 0 ? processes[0].cpu : 0;
        if (maxCpu > 80) threatLevel = 'CRITICAL';
        else if (maxCpu > 40) threatLevel = 'ELEVATED';
        else threatLevel = 'LOW';
        
      } catch (e) {
        console.error("Failed to fetch processes", e);
      }
    }, 1500);
  });

  onDestroy(() => {
    if (interval) clearInterval(interval);
  });
</script>

<div class="content">
  <div class="stat-row">
    <span>SYSTEM THREAT LEVEL</span>
    <span class="{threatLevel === 'CRITICAL' ? 'magenta' : (threatLevel === 'ELEVATED' ? 'amber' : 'cyan')}">
      {threatLevel}
    </span>
  </div>
  
  <div class="progress-bar-container">
    <div class="progress-bar {threatLevel === 'CRITICAL' ? 'bg-magenta' : (threatLevel === 'ELEVATED' ? 'bg-amber' : 'bg-cyan')}" 
         style="width: {threatLevel === 'CRITICAL' ? '95%' : (threatLevel === 'ELEVATED' ? '60%' : '20%')}"></div>
  </div>
  
  <div class="proc-list">
    <div class="proc-header">
      <span class="pid">PID</span>
      <span class="pname">PROCESS</span>
      <span class="pcpu">CPU</span>
      <span class="pmem">MEM</span>
    </div>
    
    {#each processes as p}
      <div class="proc-row">
        <span class="pid">{p.pid}</span>
        <span class="pname">{p.name.length > 12 ? p.name.substring(0, 10) + '..' : p.name}</span>
        <span class="pcpu {p.cpu > 50 ? 'magenta' : ''}">{p.cpu.toFixed(1)}%</span>
        <span class="pmem">{(p.mem / 1024 / 1024).toFixed(0)}MB</span>
      </div>
    {/each}
  </div>
</div>

<style>
  .content { padding: 5px 0; }
  .stat-row { display: flex; justify-content: space-between; margin-bottom: 10px; font-weight: 600; font-size: 1.1rem; }
  
  .cyan { color: var(--neon-cyan); text-shadow: 0 0 5px var(--neon-cyan); }
  .magenta { color: var(--neon-magenta); text-shadow: 0 0 8px var(--neon-magenta); font-weight: bold; }
  .amber { color: var(--alert-amber); text-shadow: 0 0 8px var(--alert-amber); font-weight: bold; }
  
  .bg-cyan { background: var(--neon-cyan); box-shadow: 0 0 8px var(--neon-cyan); }
  .bg-magenta { background: var(--neon-magenta); box-shadow: 0 0 8px var(--neon-magenta); }
  .bg-amber { background: var(--alert-amber); box-shadow: 0 0 8px var(--alert-amber); }
  
  .progress-bar-container { width: 100%; height: 6px; background: rgba(0, 243, 255, 0.1); margin-bottom: 20px; border-radius: 2px; overflow: hidden; }
  .progress-bar { height: 100%; transition: width 0.5s ease-out, background-color 0.5s; }
  
  .proc-list {
    font-family: var(--font-display);
    font-size: 0.8rem;
    border: 1px solid var(--hud-border);
    background: rgba(0, 243, 255, 0.05);
  }
  
  .proc-header {
    display: flex;
    padding: 6px;
    border-bottom: 1px solid var(--hud-border);
    color: rgba(0, 243, 255, 0.6);
    font-weight: bold;
  }
  
  .proc-row {
    display: flex;
    padding: 6px;
    border-bottom: 1px dashed rgba(0, 243, 255, 0.2);
    transition: background 0.2s;
  }
  .proc-row:hover {
    background: rgba(0, 243, 255, 0.15);
  }
  .proc-row:last-child { border-bottom: none; }
  
  .pid { width: 20%; color: rgba(0, 243, 255, 0.5); }
  .pname { width: 40%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .pcpu { width: 20%; text-align: right; }
  .pmem { width: 20%; text-align: right; color: rgba(0, 243, 255, 0.8); }
</style>
