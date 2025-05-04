<!-- 
	@file src/lib/components/dialogs/ResignDialog.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Dialog for resigning from the game

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	import Dialog from './Dialog.svelte';

	let { isOpen = $bindable(), sendResign } = $props();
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
			sendResign();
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
