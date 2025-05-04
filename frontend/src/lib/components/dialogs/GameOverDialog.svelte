<!-- 
	@file src/lib/components/dialogs/GameOverDialog.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Dialog for game over messages.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	import { goto } from '$app/navigation';
	import Dialog from './Dialog.svelte';

	let { isOpen = $bindable(), won, message, gameId } = $props();
</script>

<Dialog {isOpen}>
	{#if won == 'won'}
		<h3 class="dialog-emoji">🎉</h3>
		<h4 class="dialog-title">Vyhrál jsi!</h4>
		<p class="dialog-text">{message}</p>
	{:else if won == 'lost'}
		<h3 class="dialog-emoji">❌</h3>
		<h4 class="dialog-title">Prohrál jsi!</h4>
		<p class="dialog-text">{message}</p>
	{:else if won == 'draw'}
		<h3 class="dialog-emoji">⚖️</h3>
		<h4 class="dialog-title">Remíza!</h4>
		<p class="dialog-text">{message}</p>
	{:else}
		<h3 class="dialog-emoji">❓</h3>
		<h4 class="dialog-title">Neznámý výsledek!</h4>
		<p class="dialog-text">{message}</p>
	{/if}
	<button
		id="resign-confirm"
		class="dialog-button dialog-button-confirm"
		onclick={() => {
			goto('/');
		}}
	>
		Vrátit se na hlavní stránku
	</button>
	<button
		id="resign-analyze"
		class="dialog-button dialog-button-analyze"
		onclick={() => {
			goto(`/analyza-hry/${gameId}`);
		}}
	>
		Analýza hry
	</button>
	<button
		id="resign-cancel"
		class="dialog-button dialog-button-cancel"
		onclick={() => {
			isOpen = false;
		}}>Prohlédnout herní desku</button
	>
</Dialog>

<style>
	#resign-analyze {
		background-color: var(--letter-green);
		color: #fff;
		font-weight: 600;
		margin-bottom: 5px;
	}
	#resign-analyze:hover {
		background-color: var(--letter-dark-green);
	}
</style>
