<!-- 
	@file src/lib/components/dialogs/SkipDialog.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Dialog for skipping a turn in the game.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	import Dialog from './Dialog.svelte';

	let { isOpen = $bindable(), sendSkip } = $props();
</script>

<Dialog {isOpen}>
	<h3 class="dialog-emoji">⏩</h3>
	<h4 class="dialog-title">Určitě chceš tah přeskočit?</h4>
	<p class="dialog-text">
		Pokud tah přeskočíš, bude na tahu protihráč. Pokud jsi si jistý, že nemáš žádnou možnost, jak
		složit slovo, můžeš tah přeskočit.
	</p>
	<button
		id="skip-turn-confirm"
		class="dialog-button dialog-button-confirm"
		onclick={() => {
			sendSkip();
			isOpen = false;
		}}
	>
		Přeskočit tah
	</button>
	<button
		id="skip-turn-cancel"
		class="dialog-button dialog-button-cancel"
		onclick={() => {
			isOpen = false;
		}}
	>
		Pokračovat v tahu
	</button>
</Dialog>
