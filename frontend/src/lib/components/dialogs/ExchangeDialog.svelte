<script>
	import Dialog from './Dialog.svelte';

	let { isOpen = $bindable() } = $props();
</script>

<Dialog {isOpen}>
	<h3 class="dialog-emoji">🔄</h3>
	<h4 class="dialog-title">Vyber písmena k výměně</h4>
	<p class="dialog-text">
		Vybráno
		<span id="num-selected-dialog-letters">0</span> písmen
	</p>
	<button id="exchange-letters-confirm" class="dialog-button dialog-button-confirm">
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
		<div class="dialog-letter letter" id="dl1">A</div>
		<div class="dialog-letter letter" id="dl2">A</div>
		<div class="dialog-letter letter" id="dl3">A</div>
		<div class="dialog-letter letter" id="dl4">A</div>
		<div class="dialog-letter letter" id="dl5">A</div>
		<div class="dialog-letter letter" id="dl6">A</div>
		<div class="dialog-letter letter" id="dl7">A</div>
	</div>
</Dialog>

<style>
	#dialog-letters {
		margin-top: 30px;
		display: flex;
		justify-content: center;
		gap: 8px;
		height: var(--letter-size);
	}
	.dialog-letter {
		position: static !important;

		transition: transform 0.2s ease;
		cursor: pointer;
	}
	.dialog-letter:hover {
		transform: scale(1.2);
	}
	.selected-dialog-letter {
		margin-top: -30px;
	}
	.letter {
		width: var(--letter-size);
		height: var(--letter-size);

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
</style>
