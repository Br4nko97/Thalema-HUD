<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { page } from '$app/stores';
  import { togglePanel } from '$lib/windows';
  
  import MainCore from '$lib/MainCore.svelte';
  import PanelTemplate from '$lib/PanelTemplate.svelte';
  import QuantumContent from '$lib/QuantumContent.svelte';
  import RadarContent from '$lib/RadarContent.svelte';
  import ThreatContent from '$lib/ThreatContent.svelte';
  import UplinkContent from '$lib/UplinkContent.svelte';

  let panelId = '';
  let mounted = false;

  onMount(() => {
    panelId = $page.url.searchParams.get('panel') || '';
    mounted = true;
  });
</script>

{#if mounted}
  {#if !panelId}
    <MainCore />
  {:else if panelId === 'quantum'}
    <PanelTemplate title="QUANTUM PROCESSOR" id="quantum">
      <QuantumContent />
    </PanelTemplate>
  {:else if panelId === 'radar'}
    <PanelTemplate title="ENERGY SIGNATURES" id="radar">
      <RadarContent />
    </PanelTemplate>
  {:else if panelId === 'threat'}
    <PanelTemplate title="THREAT ASSESSMENT" id="threat">
      <ThreatContent />
    </PanelTemplate>
  {:else if panelId === 'uplink'}
    <PanelTemplate title="ORBITAL UPLINK" id="uplink">
      <UplinkContent />
    </PanelTemplate>
  {/if}
{/if}

<!-- We define all sub-components below inside the same file for simplicity -->

<script module>
  // We cannot easily put multiple standard components in one Svelte file, 
  // so we will export them or use Snippets in Svelte 5!
</script>
