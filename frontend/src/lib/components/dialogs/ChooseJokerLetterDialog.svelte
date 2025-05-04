<!-- 
	@file src/lib/components/dialogs/ChooseJokerLetterDialog.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Dialog for choosing a letter for the joker tile in Scrabble.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	import Dialog from './Dialog.svelte';

	let { isOpen = $bindable(), onLetterChosen } = $props();

	// Czech alphabet
	const czechLetters = [
		'A',
		'Á',
		'B',
		'C',
		'Č',
		'D',
		'Ď',
		'E',
		'É',
		'Ě',
		'F',
		'G',
		'H',
		'I',
		'Í',
		'J',
		'K',
		'L',
		'M',
		'N',
		'Ň',
		'O',
		'Ó',
		'P',
		'Q',
		'R',
		'Ř',
		'S',
		'Š',
		'T',
		'Ť',
		'U',
		'Ú',
		'Ů',
		'V',
		'W',
		'X',
		'Y',
		'Ý',
		'Z',
		'Ž'
	];

	let selectedLetter = $state('');
</script>

<Dialog {isOpen}>
	<h3 class="dialog-emoji">🃏</h3>
	<h4 class="dialog-title">Vyber písmeno pro žolíka</h4>
	<p class="dialog-text">
		{selectedLetter ? `Vybráno písmeno: ${selectedLetter}` : 'Vyberte písmeno ze seznamu'}
	</p>

	<button
		id="joker-letter-confirm"
		class="dialog-button dialog-button-confirm"
		onclick={() => {
			if (selectedLetter) {
				isOpen = false;
				onLetterChosen(selectedLetter);
			}
		}}
		disabled={!selectedLetter}
	>
		Potvrdit výběr
	</button>

	<button
		id="joker-letter-cancel"
		class="dialog-button dialog-button-cancel"
		onclick={() => {
			isOpen = false;
		}}
	>
		Zrušit
	</button>

	<div id="joker-letters-grid">
		{#each czechLetters as letter}
			<div
				class="joker-letter letter"
				onclick={() => {
					selectedLetter = letter;
				}}
				onkeydown={(event) => {
					if (event.key === 'Enter') {
						selectedLetter = letter;
					}
				}}
				tabindex="0"
				aria-selected={selectedLetter === letter}
				role="option"
				class:selected={selectedLetter === letter}
			>
				{letter}
			</div>
		{/each}
	</div>
</Dialog>

<style>
	#joker-letters-grid {
		margin-top: 30px;
		display: grid;
		grid-template-columns: repeat(7, 1fr);
		gap: 8px;
		max-width: 400px;
		margin-left: auto;
		margin-right: auto;
	}

	.joker-letter {
		position: static !important;
		cursor: pointer;
		transition: transform 0.2s ease;
		width: 40px;
		height: 40px;
		font-size: 1.2rem;
	}

	.joker-letter:hover {
		transform: scale(1.05);
	}

	.letter {
		background-color: var(--letter-green);
		border: 1px solid var(--letter-dark-green);
		border-radius: var(--border-radius);
		border-bottom: 8px solid #036508;
		box-sizing: border-box;
		box-shadow: 2px 2px 4px rgba(0, 0, 0, 0.3);

		display: flex;
		justify-content: center;
		align-items: center;

		color: white;
		font-weight: bold;
		user-select: none;
	}

	.letter.selected {
		background-color: #1e90ff;
		border: 1px solid #1a7ad3;
		border-bottom: 8px solid #1a7ad3;
		transform: scale(1.1);
	}

	/* Special styling for the "CH" letter which is wider */
	.joker-letter:nth-child(14) {
		width: 46px;
		font-size: 1rem;
	}
</style>
