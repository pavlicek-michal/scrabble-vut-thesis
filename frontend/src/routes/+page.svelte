<script>
	import { goto } from '$app/navigation';
	import { userStore } from '$lib/stores/userStore.svelte';
	import { onMount } from 'svelte';

	var nickname = '';

	function searchGame() {
		fetch('http://127.0.0.1:8000/matchmake', {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ id: nickname })
		})
			.then((response) => response.json())
			.then((data) => {
				console.log(data); // "waiting" or "matched"
			});
	}
</script>

<main>
	<h1>Skrebl.cz</h1>
	<p>Zahrej si Scrabble na naší stránce!</p>

	<label for="nickname">Tvoje přezívka</label>
	<input type="text" id="nickname" bind:value={nickname} placeholder="Zadej přezdívku" />

	<button
		onclick={() => {
			if (nickname === '') {
				alert('Zadej přezdívku');
				return;
			}
			userStore.nickname = nickname;
			searchGame();
			// navigate to /hledani-hry
			goto('/hledani-hry');
		}}>Hrát online</button
	>
</main>

<style>
	main {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100vh;
	}
	h1 {
		font-size: 2rem;
		margin-bottom: 20px;
	}
	p {
		font-size: 1.2rem;
		margin-bottom: 20px;
	}
	button {
		font-size: 1.5rem;
		text-decoration: none;
		color: #0070f3;
		padding: 10px 20px;
		border-radius: 5px;
		background-color: #f0f0f0;
		transition: background-color 0.3s ease;

		cursor: pointer;
	}
	button:hover {
		background-color: #e0e0e0;
	}
</style>
