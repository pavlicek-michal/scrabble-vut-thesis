<!-- 
	@file (app)/+page.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Main page of the application
	@details This is the main page of the application. It contains the game board and quick actions for the user.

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
	import DifficultyDialog from '$lib/components/dialogs/DifficultyDialog.svelte';
	import { Tile } from '$lib/game/tile';
	import { userStore } from '$lib/stores/userStore.svelte';
	import { onMount } from 'svelte';
	import logo from '$lib/images/skrebl.png';

	let { data } = $props();

	// Dialog state
	let showDifficultyDialog = $state(false);

	onMount(() => {
		// if it was found on the server that the user has an active game, redirect to it
		if (data.game_id) {
			alert('Momentálně máš rozehranou hru! Po odkliknutí Tě do ní přesměrujeme.');
			goto(`/hra?gameId=${data.game_id}`);
		}
	});

	let tiles = [
		new Tile('H', 1, 7, 5),
		new Tile('R', 1, 7, 6),
		new Tile('Á', 1, 7, 7),
		new Tile('T', 1, 7, 8),
		new Tile('E', 1, 8, 8),
		new Tile('Ď', 1, 9, 8)
	];

	// Handle PC game button click
	const handlePcGameClick = (e) => {
		e.preventDefault();
		showDifficultyDialog = true;
	};
</script>

<div class="main-content" class:justify-center={!userStore.nickname}>
	{#if userStore.nickname}
		<UserHeader />
	{/if}

	<section class="game-section">
		<div class="gameboard-wrapper">
			<GameBoard {tiles} />
		</div>

		<div class="quick-actions">
			<h1>Zahrej si</h1>
			<img src={logo} alt="" />
			<p>Bakalářská práce Michala Pavlíčka, studenta VUT FIT v Brně.</p>
			{#if userStore.nickname}
				<a href="/hledani-hry">Najít online hru</a>
				<a href="/seznam-her">Analyzovat hru</a>
				<a href="/hra-pc" onclick={handlePcGameClick}>Hra proti počítači</a>
			{:else}
				<a href="/registrace">Zaregistrovat se</a>
				<a href="/prihlaseni">Přihlásit se</a>
			{/if}
		</div>
	</section>

	<!-- Difficulty selection dialog -->
	{#if showDifficultyDialog}
		<!-- svelte-ignore a11y_no_static_element_interactions -->
		<div
			id="dialogs"
			onkeydown={(e) => {
				if (e.key === 'Escape') {
					showDifficultyDialog = false;
				}
			}}
			onclick={(e) => {
				if (e.target.id !== 'dialogs') {
					return;
				}
				showDifficultyDialog = false;
			}}
		>
			<DifficultyDialog bind:isOpen={showDifficultyDialog} />
		</div>
	{/if}
</div>

<style>
	#dialogs {
		display: flex;
		justify-content: center;
		align-items: center;

		position: fixed;
		top: 0;
		left: 0;
		right: 0;
		bottom: 0;

		background-color: rgba(0, 0, 0, 0.5);

		z-index: 1000000;

		cursor: pointer;
	}

	/* Main Content */
	.main-content {
		flex: 1;
		padding: 20px;
		display: flex;
		flex-direction: column;
		justify-content: flex-start;
		gap: 20px;
	}

	.game-section {
		display: flex;
		gap: 20px;
	}

	.gameboard-wrapper {
		background-color: var(--bg-color);

		width: fit-content;

		padding: 24px;
		border-radius: var(--border-radius);
	}

	.quick-actions {
		display: flex;
		flex-direction: column;
		align-items: center;
		width: 100%;

		padding: 0 calc((100% - 85rem) / 2);
		box-sizing: border-box;
	}
	.quick-actions h1 {
		font-size: 3rem;
		margin-top: 0;
		margin-bottom: 10px;
		color: var(--text-color);
	}
	.quick-actions img {
		width: 100%;
		max-width: 320px;
	}
	.quick-actions p {
		font-size: 1.5rem;
		text-align: center;
		color: var(--text-color);
	}
	.quick-actions a {
		font-size: 1.5rem;
		font-weight: 700;

		text-decoration: none;
		padding: 15px 20px;
		margin-top: 10px;
		border-radius: var(--border-radius);
		border: 4px solid var(--primary);
		background-color: var(--letter-green);
		color: white;

		box-sizing: border-box;

		width: 100%;

		transition: all 0.3s ease;
	}
	.quick-actions a:hover {
		background-color: #167b13cc;
	}

	@media (min-width: 1350px) {
		.justify-center {
			justify-content: center;
		}
	}

	@media (max-width: 1350px) {
		.game-section {
			flex-direction: column-reverse;
		}
		.quick-actions {
			padding: 20px calc((100% - 50rem) / 2);
		}
		.quick-actions a {
			width: fit-content;
		}
		.gameboard-wrapper {
			align-self: center;
		}
	}

	@media (max-width: 1000px) {
		.quick-actions {
			padding: 0px calc((100% - 40rem) / 2);
		}
		.quick-actions a {
			width: fit-content;
		}
		.gameboard-wrapper {
			display: none;
		}

		.main-content {
			gap: 15px;

			justify-content: flex-start;
		}
		.main-content h1 {
			font-size: 2rem;
		}
		.main-content img {
			max-width: 240px;
		}
		.main-content p {
			font-size: 1.2rem;
			margin: 10px 0;
		}
		.main-content a {
			font-size: 1.2rem;
			padding: 10px 25px;
		}
	}
</style>
