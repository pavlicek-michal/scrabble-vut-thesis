<!-- 
	@file (app)/hledani-hry/+page.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Matchmaking page for the game
	@details This file contains the matchmaking page for the game.
			 It displays the current status of the matchmaking process
			 and allows the user to cancel the search.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	import { goto } from '$app/navigation';
	import GameBoard from '$lib/components/GameBoard.svelte';
	import UserHeader from '$lib/components/UserHeader.svelte';
	import { createBoard } from '$lib/game/tilePlacement';
	import { userStore } from '$lib/stores/userStore.svelte';
	import { redirect } from '@sveltejs/kit';
	import { onDestroy, onMount } from 'svelte';

	/**
	 * REST API function to search for a game.
	 * If there is already a player waiting for a game,
	 * the game is created and the player is connected to it.
	 * If there is no player waiting for a game, WebSocket connection is created
	 * and the player is added to the waiting queue (this is done in the onMount).
	 * @param id
	 */
	function searchGame(id) {
		fetch(import.meta.env.VITE_API_SERVER + '/matchmake/', {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ id: id.toString() })
		})
			.then((response) => {
				return response.json();
			})
			.then((data) => {
				if (data.status === 'matched') {
					currentMilestone = 2;
				} else if (data.status === 'waiting') {
					currentMilestone = 1;
				} else {
					console.error('Error:', data);
				}
			});
	}

	let ws;
	/**
	 * WebSocket connection to the server used for waiting
	 * on another player to join the queue.
	 */
	onMount(() => {
		const wsServer = import.meta.env.VITE_WS_SERVER;
		ws = new WebSocket(`${wsServer}/ws/connect/${userStore.id}/`);
		ws.onmessage = (event) => {
			const data = JSON.parse(event.data);
			console.log('Received:', data);
			if (data.status === 'waiting') {
			} else if (data.status === 'failed') {
				failedMilestone = 0;
			} else if (data.status === 'matched') {
				currentMilestone = 2;
				// close the WebSocket connection
				ws.close();

				// create a new game board (used to be a problem if new game was started
				// without refreshing the page)
				createBoard();

				//load the game page which fetches the game data (player rack, enemy...)
				goto(`/hra?gameId=${data.game_id}`);
			}
		};
		ws.onerror = (e) => {
			failedMilestone = 0;
		};

		searchGame(userStore.id);
	});

	onDestroy(() => {
		// close the WebSocket connection
		if (ws) {
			ws.close();
		}
	});

	let milestones = [
		{ name: 'Připojení k serveru' },
		{ name: 'Čekání na hráče' },
		{ name: 'Vytváření hry' }
	];

	let failedMilestone = -1;
	let currentMilestone = 0;

	let time = 0;
	let interval = setInterval(() => {
		if (currentMilestone == milestones.length) {
			clearInterval(interval);
		}
		if (failedMilestone == 0) {
			clearInterval(interval);
		}
		time++;
	}, 1000);
</script>

<section id="game-search">
	<UserHeader />

	<div class="main-content">
		<h1>Hledání hry</h1>

		<img src="board.png" alt="" width="500px" id="board-image" />

		<div class="progress-section">
			{#each milestones as milestone, index}
				<div
					class="milestone"
					class:completed={currentMilestone > index}
					class:pending={currentMilestone == index}
					class:failed={failedMilestone == index}
				>
					<div class="milestone-circle">{index + 1}</div>
					<p>{milestone.name}</p>
				</div>
			{/each}
		</div>

		<p id="time-waiting">{time} sekund</p>

		<button
			id="cancel-search"
			onclick={() => {
				if (ws) {
					ws.close();
				}
				goto('/');
			}}>Zrušit hledání</button
		>
	</div>
</section>

<style>
	h1 {
		font-size: 2.2rem;
		color: var(--text-color);
		margin: 0;
		text-align: center;
	}
	#game-search {
		text-align: center;
		width: 100%;
		padding: 20px;

		display: flex;
		flex-direction: column;
		gap: 20px;
	}
	.main-content {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 12px;
		padding: 20px;
		border-radius: var(--border-radius);
		border: 1px solid #ccc;
	}

	#board-image {
		user-select: none;
		pointer-events: none;
	}

	#time-waiting {
		font-size: 1.2rem;
		font-weight: 400;
		color: var(--text-color);
		margin: 0;
		text-align: center;
	}

	.progress-section {
		display: flex;
		gap: 100px;
		justify-content: center;
		align-items: center;
		padding: 10px;
		border-radius: var(--border-radius);
		width: fit-content;
		margin: 0 auto;
	}

	.milestone {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 10px;
		position: relative;

		width: 200px;
	}

	.milestone-circle {
		width: 50px;
		height: 50px;
		border-radius: var(--border-radius);
		border: 2px solid var(--primary);
		display: flex;
		align-items: center;
		justify-content: center;
		font-size: 1.5rem;
		font-weight: 700;
		color: var(--text-color);
		background-color: white;

		position: relative;
	}

	.milestone.completed .milestone-circle {
		background-color: var(--primary);
	}

	.milestone:not(:last-child) .milestone-circle::after {
		content: '';
		width: 250px;
		height: 2px;
		background-color: var(--primary);
		position: absolute;
		top: 25px;
		left: 100%;

		z-index: 0;
	}
	.pending .milestone-circle {
		animation: pulse 1.5s infinite;
	}
	.failed .milestone-circle {
		background-color: red !important;
		color: white !important;
		border-color: white !important;
	}
	@keyframes pulse {
		0% {
			background-color: var(--primary);
		}
		50% {
			background-color: white;
		}
		100% {
			background-color: var(--primary);
		}
	}

	.milestone p {
		font-size: 1.5rem;
		text-align: center;
		color: var(--text-color);
		margin: 0;
	}

	#cancel-search {
		background-color: #dc3545;
		color: white;
		font-size: 1.5rem;
		padding: 10px 20px;
		border-radius: var(--border-radius);
		border: none;
		cursor: pointer;

		transition: background-color 0.3s;
	}
	#cancel-search:hover {
		background-color: #c82333;
	}

	@media (max-width: 768px) {
		.progress-section {
			flex-direction: column;
			gap: 10px;
		}
		.milestone:not(:last-child) .milestone-circle::after {
			width: 0px;
		}
		.milestone-circle {
			width: 40px;
			height: 40px;
			font-size: 1.2rem;
		}
		.milestone p {
			font-size: 1.2rem;
		}

		img {
			width: 100%;
			max-width: 200px;
		}
		h1 {
			font-size: 2rem;
		}
	}
</style>
