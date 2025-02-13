<script>
	import { onMount } from 'svelte';

	let socket;
	let inputMessage = $state('');
	let messages = $state([]);
	let readyState = $state(3);

	function connect() {
		socket = new WebSocket('ws://e23b-85-193-2-70.ngrok-free.app/ws');

		readyState = socket.readyState;

		socket.onopen = () => {
			messages.push('INFO: Connected to server');

			console.log('INFO: Connected to server: readyState = ' + socket.readyState);
			readyState = socket.readyState;
		};

		socket.onmessage = (event) => {
			console.log('INFO: Received message: ' + event.data);
			messages.push(event.data);
			readyState = socket.readyState;
		};

		socket.onclose = () => {
			messages.push('INFO: Connection closed');
			readyState = socket.readyState;
		};

		socket.onerror = (error) => {
			messages.push(`ERROR: ${error}`);
			readyState = socket.readyState;
		};
	}

	function sendMessage() {
		if (socket && socket.readyState == WebSocket.OPEN) {
			console.log('INFO: Sending message: ' + inputMessage);
			socket.send(inputMessage);
			inputMessage = '';
		}
	}

	function disconnect() {
		if (socket) {
			socket.close();
			readyState = socket.readyState;
		}
	}
</script>

<h1>Websocket test: {readyState}</h1>

<button onclick={connect}>Connect</button>
<button onclick={disconnect}>Disconnect</button>

<br />
<br />

<input id="message" type="text" placeholder="Type message..." bind:value={inputMessage} />
<button onclick={sendMessage}>Send</button>
<ul id="messages">
	{#each messages as message}
		<li>{message}</li>
	{/each}
</ul>

<style>
	ul {
		list-style-type: none;
		padding: 0;
	}

	li {
		padding: 0.5em;
		border-bottom: 1px solid #ccc;
	}

	:global(html) {
		margin: 0;
		padding: 0;
	}
	:global(body) {
		font-family: 'Open Sans', 'Helvetica Neue', sans-serif;

		margin: 0 20px;
		padding: 0;
	}

	h1 {
		color: #333;
	}

	button {
		padding: 0.5em 1em;
		background-color: #333;
		color: white;
		border: none;
		border-radius: 5px;
		cursor: pointer;
	}

	button:hover {
		background-color: #444;
	}

	input {
		padding: 0.5em;
		border: 1px solid #ccc;
		border-radius: 5px;
	}
</style>
