<!-- 
	@file src/lib/components/dialogs/Dialog.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Parent component for all dialogs
	@details This component is a parent component for all dialogs.
			 It is used to display a dialog with a title, text, and a button.
			 The button can be used to close the dialog or to perform an action.
			 The dialog can also be closed by clicking outside of it.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	let { children, isOpen = $bindable() } = $props();
</script>

{#if isOpen}
	<aside class="dialog">
		{#if children}
			{@render children()}
		{:else}
			<p>fallback content</p>
		{/if}
	</aside>
{/if}

<style>
	.dialog {
		display: flex;
		flex-direction: column;
		gap: 10px;

		background-color: var(--primary);
		border-radius: var(--border-radius);
		border: 3px solid var(--grey-border);

		padding: 20px;

		width: 400px;

		font-size: 1.2rem;
		font-weight: 500;

		cursor: default;
	}

	:global(.dialog-emoji) {
		margin: 0;
		font-size: 4rem;
		font-weight: 600;

		text-align: center;
	}
	:global(.dialog-title) {
		margin: 0;
		font-size: 1.5rem;
		font-weight: 500;

		text-align: center;

		color: #333;
	}

	:global(.dialog-text) {
		margin: 0;
		text-align: center;

		font-weight: 400;
		font-size: 1rem;

		color: #333;
	}
	:global(.dialog-button) {
		padding: 15px;
		border-radius: var(--border-radius);
		box-sizing: border-box;

		width: 100%;

		font-size: 1.2rem;
		font-weight: 500;

		cursor: pointer;
		transition: background-color 0.2s ease;
	}
	:global(.dialog-button-confirm:disabled) {
		cursor: not-allowed !important;

		filter: opacity(0.5);
	}
	:global(.dialog-button-confirm) {
		background-color: #1e90ff;
		color: white;

		font-weight: bold;

		transition: background-color 0.2s ease;

		border: 2px solid white;
		/* box shadow as another border */
		box-shadow: 0 0 0 1px #1e90ff;

		margin-top: 20px;
		margin-bottom: 5px;
	}
	:global(.dialog-button-confirm:hover) {
		background-color: #1775d4;
		box-shadow: 0 0 0 1px #1c86ee;
	}

	:global(.dialog-button-cancel) {
		background-color: transparent;
		color: #333;
		font-weight: bold;

		transition: background-color 0.2s ease;

		border: none;

		padding: 0 !important;
	}
	:global(.dialog-button-cancel:hover) {
		text-decoration: underline;
	}

	@media (max-width: 768px) {
		aside {
			margin: 10px;
		}
	}
</style>
