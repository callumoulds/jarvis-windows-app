<script>
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/tauri';
  import { listen } from '@tauri-apps/api/event';

  let messages = [];
  let input = '';
  let sports = { cov: 'Loading...', f1: 'Loading...' };
  let voiceRecording = false;

  onMount(() => {
    // Connect to VPS WebSocket
    const ws = new WebSocket('ws://72.62.213.232:18789');
    ws.onmessage = (e) => messages = [...messages, e.data];

    // Live Sports Update (simulated cron)
    setInterval(updateSports, 300000);
    updateSports();

    // Voice Listen
    listen('voice-data', handleVoice);
  });

  async function updateSports() {
    // Fetch Coventry (FotMob)
    const cov = await invoke('fetch', { url: 'https://www.fotmob.com/api/teams?id=8657' });
    sports.cov = cov.data.latestScore || 'No recent matches';

    // Fetch F1 (Ergast)
    const f1 = await invoke('fetch', { url: 'https://ergast.com/api/f1/current/driverStandings.json' });
    sports.f1 = f1.MRData.StandingsTable.StandingsLists[0].DriverStandings.slice(0,3).map(d => `${d.position}: ${d.Driver.givenName} ${d.points}pts`).join('\n');
  }

  function send() {
    messages = [...messages, `You: ${input}`];
    // Send to VPS
    invoke('send_message', { msg: input });
    input = '';
  }

  function startVoice() {
    voiceRecording = true;
    invoke('start_voice_record');
  }

  function stopVoice() {
    voiceRecording = false;
    invoke('stop_voice_record');
  }

  function handleVoice(event) {
    // Transcribe with Whisper, send to VPS, play TTS response
    const transcript = event.payload;
    send(transcript);
    // TTS response
    invoke('play_tts', { text: 'Response from Jarvis' });
  }

  function handleDrop(e) {
    e.preventDefault();
    const files = e.dataTransfer.files;
    for (let file of files) {
      invoke('upload_file', { path: file.path });
    }
  }
</script>

<div class="grid grid-cols-2 h-screen bg-gray-900 text-white font-sans">
  <div class="p-4 border-r border-gray-700">
    <h1 class="text-2xl mb-4">Sports Live</h1>
    <div class="mb-6">
      <h2 class="text-xl">Coventry City</h2>
      <p class="text-gray-300">{sports.cov}</p>
    </div>
    <div>
      <h2 class="text-xl">F1 Standings</h2>
      <p class="text-gray-300">{sports.f1}</p>
    </div>
  </div>
  <div class="p-4 flex flex-col">
    <div class="flex-1 overflow-y-auto mb-4">
      {#each messages as msg}
        <p class="mb-2">{msg}</p>
      {/each}
    </div>
    <div class="flex">
      <input bind:value={input} on:keydown={(e) => e.key === 'Enter' && send()} class="flex-1 bg-gray-800 p-2 rounded-l" placeholder="Type message...">
      <button on:click={send} class="bg-blue-600 p-2 rounded-r">Send</button>
      <button on:mousedown={startVoice} on:mouseup={stopVoice} class="ml-2 bg-green-600 p-2 rounded {voiceRecording ? 'bg-red-600' : ''}">🎤</button>
    </div>
  </div>
</div>

<style global>
  @import 'tailwindcss/base';
  @import 'tailwindcss/components';
  @import 'tailwindcss/utilities';
  body { background: rgba(0,0,0,0.5); backdrop-filter: blur(10px); }
</style>