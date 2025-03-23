<script>
	import { goto } from '$app/navigation';
	import GameBoard from '$lib/components/GameBoard.svelte';
	import UserHeader from '$lib/components/UserHeader.svelte';
	import { Tile } from '$lib/game/tile';
	import { userStore } from '$lib/stores/userStore.svelte';
	import { onMount } from 'svelte';

	let tiles = [
		new Tile('H', 1, 7, 5),
		new Tile('R', 1, 7, 6),
		new Tile('Á', 1, 7, 7),
		new Tile('T', 1, 7, 8),
		new Tile('E', 1, 8, 8),
		new Tile('Ď', 1, 9, 8)
	];
</script>

<div class="main-content">
	<UserHeader />

	<section class="game-section">
		<div class="gameboard-wrapper">
			<GameBoard {tiles} />
		</div>

		<div class="quick-actions">
			<h1>Zahrej si</h1>
			<img src="skrebl.png" alt="" />
			<p>Nejnovější platforma pro online hraní a analýzu Scrabble v České republice.</p>
			<a href="/hledani-hry">Hrát jako host</a>
			<a href="">Analyzovat hru</a>
			<a href="/registrace">Zaregistrovat se</a>
			<a href="/prihlaseni">Přihlásit se</a>
		</div>
	</section>
</div>

<style>
	/* Main Content */
	.main-content {
		flex: 1;
		padding: 20px;
		display: flex;
		flex-direction: column;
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

		width: 100%;

		transition: all 0.3s ease;
	}
	.quick-actions a:hover {
		background-color: #167b13cc;
	}
</style>
