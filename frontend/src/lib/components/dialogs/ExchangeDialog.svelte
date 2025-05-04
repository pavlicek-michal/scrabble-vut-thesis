<!-- 
	@file src/lib/components/dialogs/ExchangeDialog.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Dialog for exchanging letters in the game.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	import Tile from '../Tile.svelte';
	import Dialog from './Dialog.svelte';

	let { isOpen = $bindable(), tiles, sendExchange } = $props();

	let chosenForExchange = $state([false, false, false, false, false, false, false]);
	let chosenForExchangeLength = $derived(chosenForExchange.filter((chosen) => chosen).length);
</script>

<Dialog {isOpen}>
	<h3 class="dialog-emoji">🔄</h3>
	<h4 class="dialog-title">Vyber písmena k výměně</h4>
	<p class="dialog-text">
		Vybráno
		<span id="num-selected-dialog-letters">{chosenForExchangeLength}</span>
		{chosenForExchangeLength === 0 || chosenForExchangeLength > 4
			? 'písmen'
			: chosenForExchangeLength === 1
				? 'písmeno'
				: 'písmena'}
	</p>
	<button
		id="exchange-letters-confirm"
		class="dialog-button dialog-button-confirm"
		onclick={() => {
			isOpen = false;

			let chosenTiles = '';
			for (let i = 0; i < tiles.length; i++) {
				if (chosenForExchange[i]) {
					chosenTiles += tiles[i].letter;
				}
			}

			sendExchange(chosenTiles);
		}}
		disabled={chosenForExchangeLength === 0}
	>
		Vyměnit písmena
	</button>
	<button
		id="exchange-letters-cancel"
		class="dialog-button dialog-button-cancel"
		onclick={() => {
			isOpen = false;
		}}
	>
		Zrušit výměnu
	</button>

	<div id="dialog-letters">
		{#each tiles as tile, index (tile.id)}
			<div
				class="dialog-letter letter"
				id="dl7"
				onclick={() => {
					chosenForExchange[index] = !chosenForExchange[index];
				}}
				onkeydown={() => {
					if (event.key === 'Enter') {
						chosenForExchange[index] = !chosenForExchange[index];
					}
				}}
				tabindex="0"
				aria-checked={chosenForExchange[index]}
				role="checkbox"
				class:chosen={chosenForExchange[index]}
			>
				{tile.getLetter()}
			</div>
		{/each}
	</div>
</Dialog>

<style>
	#dialog-letters {
		margin-top: 30px;
		display: flex;
		justify-content: center;
		gap: 8px;
	}
	.dialog-letter {
		position: static !important;

		transition: transform 0.2s ease;
		cursor: pointer;
	}
	.dialog-letter:hover {
		transform: scale(1.05);
	}
	.letter {
		width: 46px;
		height: 46px;

		background-color: var(--letter-green);

		border: 1px solid var(--letter-dark-green);
		border-radius: var(--border-radius);
		border-bottom: 8px solid #036508;
		box-sizing: border-box;
		box-shadow: 2px 2px 4px rgba(0, 0, 0, 0.3);

		display: flex;
		justify-content: center;
		align-items: center;

		font-size: 1.5rem;
		color: white;
		font-weight: bold;

		user-select: none;

		transition: 0.2s;

		position: absolute;
	}
	.letter.chosen {
		background-color: #ff1e1e;
		border: 1px solid #d31a1a;
		border-bottom: 8px solid #d31a1a;

		transform: scale(1.1);
		margin-top: -20px;
	}
</style>
