<script>
	import { userStore } from '$lib/stores/userStore.svelte';
	import { onMount } from 'svelte';

	onMount(() => {
		const ws = new WebSocket(`ws://127.0.0.1:8000/ws/connect/${userStore.nickname}`);
		ws.onopen = () => console.log('WebSocket connected');
		ws.onmessage = (event) => {
			const data = JSON.parse(event.data);
			console.log('Received:', data);
			if (data.status === 'connected') {
				document.body.innerHTML = '<h1>Connected, please wait...</h1>';
			} else if (data.status === 'waiting') {
				document.body.innerHTML = '<h1>Loading...</h1>';
			} else if (data.status === 'matched') {
				console.log('data', data);
				startGame(data.game_id);
				// close the WebSocket connection
				ws.close();
			}
		};
	});

	function startGame(gameId) {
		document.body.innerHTML = `<h1>Game Started! ID: ${gameId}</h1>`;
	}
</script>

<h1>Hledání hry...</h1>
