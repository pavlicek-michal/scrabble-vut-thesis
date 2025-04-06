<script>
	import Dialog from './Dialog.svelte';

	let { isOpen = $bindable(), ws } = $props();
</script>

<Dialog {isOpen}>
	<h3 class="dialog-emoji">🏳️</h3>
	<h4 class="dialog-title">Určitě chceš hru vzdát?</h4>
	<p class="dialog-text">
		I když je rozdíl ve skóre markantní, je vůči protihráči slušné hru dohrát. Pokud se vzdáš,
		automaticky partii prohráváš.
	</p>
	<button
		id="resign-confirm"
		class="dialog-button dialog-button-confirm"
		onclick={() => {
			ws.send(
				JSON.stringify({
					type: 'resign'
				})
			);
			isOpen = false;
		}}>Vzdát se</button
	>
	<button
		id="resign-cancel"
		class="dialog-button dialog-button-cancel"
		onclick={() => {
			isOpen = false;
		}}>Pokračovat ve hře</button
	>
</Dialog>
