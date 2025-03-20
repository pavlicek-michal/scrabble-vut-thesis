<script>
	import Dialog from './Dialog.svelte';

	let { isOpen = $bindable() } = $props();
</script>

<Dialog {isOpen}>
	<h3 class="dialog-emoji">⏩</h3>
	<h4 class="dialog-title">Určitě chceš tah přeskočit?</h4>
	<p class="dialog-text">
		Pokud tah přeskočíš, bude na tahu protihráč. Pokud jsi si jistý, že nemáš žádnou možnost, jak
		složit slovo, můžeš tah přeskočit.
	</p>
	<button id="skip-turn-confirm" class="dialog-button dialog-button-confirm">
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
