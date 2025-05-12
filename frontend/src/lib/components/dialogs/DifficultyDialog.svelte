<!-- 
	@file src/lib/components/dialogs/DifficultyDialog.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Dialog for choosing difficulty level in Scrabble.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	import { goto } from '$app/navigation';
	import Dialog from './Dialog.svelte';

	let { isOpen = $bindable() } = $props();

	// Difficulty selection handler
	const handleSelectDifficulty = (difficulty) => {
		goto(`/hra-pc?obtiznost=${difficulty}`);
	};
</script>

<Dialog {isOpen}>
	<h3 class="dialog-emoji">🤖</h3>
	<h4 class="dialog-title">Vyber obtížnost počítače</h4>
	<p class="dialog-text">
		Zvol si, jak těžkého protihráče chceš. Hladová vybírá vždy nejvíce bodovaný tah. Statická
		evaluace bere v potaz písmena ponechaná na zásobníku.
	</p>
	<button class="dialog-button dialog-button-confirm" onclick={() => handleSelectDifficulty(0)}>
		Hladová
	</button>
	<button class="dialog-button dialog-button-harder" onclick={() => handleSelectDifficulty(1)}>
		Statická evaluace
	</button>
	<button class="dialog-button dialog-button-hardest" onclick={() => handleSelectDifficulty(2)}>
		Monte Carlo + Minimax
	</button>
	<button
		class="dialog-button dialog-button-cancel"
		onclick={() => {
			isOpen = false;
		}}
	>
		Zrušit
	</button>
</Dialog>

<style>
	.dialog-button-harder {
		background-color: #ff1e1e;
		color: white;

		font-weight: bold !important;

		transition: background-color 0.2s ease;

		border: 2px solid white;
		/* box shadow as another border */
		box-shadow: 0 0 0 1px #ff1e1e;

		padding: 15px;
		border-radius: var(--border-radius);
		box-sizing: border-box;

		width: 100%;

		font-size: 1.2rem;
		font-weight: 500;

		cursor: pointer;
	}
	.dialog-button-harder:hover {
		background-color: #d31a1a;
		box-shadow: 0 0 0 1px #d31a1a;
	}
	.dialog-button-hardest {
		background-color: black;
		color: white;

		font-weight: bold !important;

		transition: background-color 0.2s ease;

		border: 2px solid white;
		/* box shadow as another border */
		box-shadow: 0 0 0 1px black;

		padding: 15px;
		border-radius: var(--border-radius);
		box-sizing: border-box;

		width: 100%;

		font-size: 1.2rem;
		font-weight: 500;

		margin-bottom: 20px;

		cursor: pointer;
	}
	.dialog-button-hardest:hover {
		background-color: #333;
		box-shadow: 0 0 0 1px #333;
	}
</style>
