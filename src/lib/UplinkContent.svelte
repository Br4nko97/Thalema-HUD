<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  let disks: any[] = [];
  let interval: any;

  onMount(() => {
    interval = setInterval(async () => {
      try {
        disks = await invoke('get_disks_stats');
      } catch (e) {
        console.error("Failed to fetch disks", e);
      }
    }, 2000); // Storage doesn't change wildly, update every 2s
  });

  onDestroy(() => {
    if (interval) clearInterval(interval);
  });
  
  function getDiskPercent(used: number, total: number) {
    if (total === 0) return 0;
    return (used / total) * 100;
  }
</script>

<div class="content">
  <div class="header">
    <span>SYSTEM STORAGE NODES</span>
  </div>
  
  <div class="disks-container">
    {#each disks as disk}
      <div class="disk-item">
        <div class="disk-info">
          <span class="disk-name">[{disk.name}]</span>
          <span class="disk-size">
            {(disk.used / 1024 / 1024 / 1024).toFixed(0)}G / {(disk.total / 1024 / 1024 / 1024).toFixed(0)}G
          </span>
        </div>
        <div class="disk-bar-bg">
          <div class="disk-bar" style="width: {getDiskPercent(disk.used, disk.total)}%"></div>
        </div>
        <div class="disk-percent">{getDiskPercent(disk.used, disk.total).toFixed(1)}%</div>
      </div>
    {/each}
    
    {#if disks.length === 0}
      <div class="scanning">SCANNING STORAGE NODES...</div>
    {/if}
  </div>
  
  <div class="hex-log">
    <div class="hex-line"><span>[SYS] STORAGE LINK ACTIVE</span><span class="cyan">[OK]</span></div>
    <div class="hex-line"><span>[SYS] CLUSTER INTEGRITY</span><span class="cyan">100%</span></div>
    <div class="hex-line"><span>[NET] UPLINK STATUS</span><span class="cyan">SECURE</span></div>
  </div>
</div>

<style>
  .content { padding: 5px 0; display: flex; flex-direction: column; height: 100%; }
  
  .header { font-weight: bold; font-size: 1.1rem; border-bottom: 1px solid var(--hud-border); padding-bottom: 5px; margin-bottom: 15px; }
  
  .disks-container { flex: 1; overflow-y: auto; padding-right: 5px; }
  .disks-container::-webkit-scrollbar { width: 2px; }
  .disks-container::-webkit-scrollbar-thumb { background: var(--neon-cyan); }
  
  .disk-item { margin-bottom: 15px; }
  
  .disk-info { display: flex; justify-content: space-between; font-size: 0.9rem; margin-bottom: 4px; }
  .disk-name { font-family: var(--font-display); color: var(--neon-cyan); }
  .disk-size { color: rgba(0, 243, 255, 0.7); }
  
  .disk-bar-bg { width: 100%; height: 8px; background: rgba(0, 243, 255, 0.1); border: 1px solid rgba(0, 243, 255, 0.2); position: relative; }
  .disk-bar { height: 100%; background: linear-gradient(90deg, rgba(0,243,255,0.5) 0%, var(--neon-cyan) 100%); transition: width 0.5s ease-out; box-shadow: 0 0 5px var(--neon-cyan); }
  
  .disk-percent { text-align: right; font-size: 0.8rem; font-family: var(--font-display); margin-top: 2px; color: var(--neon-cyan); text-shadow: 0 0 3px var(--neon-cyan); }
  
  .scanning { text-align: center; font-family: var(--font-display); color: rgba(0,243,255,0.5); animation: blink 1.5s infinite; }
  @keyframes blink { 0%, 100% { opacity: 1; } 50% { opacity: 0.3; } }
  
  .hex-log { font-family: var(--font-display); font-size: 0.8rem; color: rgba(0, 243, 255, 0.6); border-top: 1px solid var(--hud-border); padding-top: 10px; margin-top: 10px; }
  .hex-line { display: flex; justify-content: space-between; padding: 2px 0; }
  .cyan { color: var(--neon-cyan); text-shadow: 0 0 5px var(--neon-cyan); }
</style>
