<!-- 
	@file (app)/seznam-her/+page.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Displays a list of games played by the user in the past.
	@details
		- The page displays a list of games played by the user, showing the game ID, date, and players with their scores.
		- Each game is clickable and leads to a detailed analysis of that game.
		- If no games are found, a message is displayed instead.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	import UserHeader from '$lib/components/UserHeader.svelte';
	import MiniBoard from '$lib/components/MiniBoard.svelte'; // We'll create this component
	import { onMount } from 'svelte';

	let { data } = $props();
	let games = data.games;
	let error = $state(null);
</script>

<div class="games-container">
	{#if error}
		<p class="error">Error: {error}</p>
	{:else if games.length === 0}
		<UserHeader />
		<p class="no-games">Nenalezena žádná hra.</p>
	{:else}
		<UserHeader />
		<h1>Tvé odehrané hry</h1>
		<div class="games-list">
			{#each games as game}
				<a href={'/analyza-hry/' + game.game_id} class="game-item">
					<div class="game-header">
						<span class="game-id">ID hry: {game.game_id.substring(0, 8)}...</span>
						<span class="game-date">{game.created_at}</span>
					</div>

					<!-- Mini game board preview -->
					<div class="board-preview">
						<MiniBoard moves={game.moves} />
					</div>

					<div class="players-container">
						<div class="player">
							<h3>{game.player1_nickname}</h3>
							<p>Body: <strong>{game.player1_points}</strong></p>
						</div>
						<div class="vs">VS</div>
						<div class="player">
							<h3>{game.player2_nickname || 'Počítač'}</h3>
							<p>Body: <strong>{game.player2_points}</strong></p>
						</div>
					</div>
				</a>
			{/each}
		</div>
	{/if}
</div>

<style>
	.games-container {
		margin: 0 auto;
		padding: 1rem;
		display: flex;
		flex-direction: column;
		align-items: center;
		width: 100%;
	}

	h1 {
		color: #333;
		margin-bottom: 1.5rem;
	}

	.error,
	.no-games {
		text-align: center;
		padding: 2rem;
		color: #333;
	}

	.error {
		color: red;
	}

	.games-list {
		padding: 0;
		display: flex;
		align-items: baseline;
		gap: 1rem;
		justify-content: center;
		flex-wrap: wrap;
	}

	.game-item {
		background-color: #fff;
		border: 1px solid #333;
		border-radius: 8px;
		margin-bottom: 1rem;
		padding: 1rem;
		display: flex;
		flex-direction: column;
		text-decoration: none;
		color: #333;
		transition: background-color 0.3s ease;
		width: 300px;
	}

	.game-header {
		margin-bottom: 0.5rem;
		font-size: 0.8rem;
		color: #666;
		display: flex;
		justify-content: space-between;
	}

	.board-preview {
		margin: 0.5rem 0;
		display: flex;
		justify-content: center;
	}

	.players-container {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-top: 0.5rem;
	}

	.player {
		flex: 1;
		padding: 0.5rem;
	}

	.player h3 {
		margin: 0;
		font-size: 1.2rem;
	}

	.player p {
		margin: 5px 0;
	}

	.vs {
		padding: 0 1rem;
		font-weight: bold;
		color: #333;
	}

	.game-item:hover {
		background-color: var(--bg-color);
		cursor: pointer;
	}
</style>
