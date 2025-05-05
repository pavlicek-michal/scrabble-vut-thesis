<!-- 
	@file src/lib/components/Toasts.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Toast notifications for the game using toast store

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<!-- A component for showing toasts that get added through the toast store -->
<script>
	import { fade, fly } from 'svelte/transition';
	import { getToasts, removeToast, toasts } from '$lib/stores/toast.svelte.js';
</script>

<div class="toasts-wrapper">
	{#each toasts as toast (toast.id)}
		<!-- svelte-ignore a11y_click_events_have_key_events -->
		<!-- svelte-ignore a11y_no_static_element_interactions -->
		<div
			class="toast-container"
			in:fly={{ y: 50, duration: 300 }}
			out:fade={{ duration: 200 }}
			on:click={() => removeToast(toast.id)}
		>
			<div class={`toast toast-${toast.type}`}>
				{toast.message}
			</div>
		</div>
	{/each}
</div>

<style>
	.toasts-wrapper {
		position: fixed;
		bottom: 0;
		right: 0;
		padding: 20px;
		display: flex;
		flex-direction: column;
		gap: 10px;
		max-width: 100%;
		box-sizing: border-box;
		z-index: 1000;
	}

	.toast-container {
		cursor: pointer;
		transition: transform 0.2s ease;
		max-width: 20rem;
		width: 100%;
	}

	.toast-container:hover {
		transform: translateY(-3px);
	}

	.toast {
		padding: 15px 20px;
		border-radius: var(--border-radius);
		box-shadow: 0 0.25rem 0.75rem rgba(0, 0, 0, 0.15);
		color: white;

		font-size: 20px;
		font-weight: 500;
	}

	.toast-info {
		background-color: #3498db;
	}

	.toast-success {
		background-color: #2ecc71;
	}

	.toast-error {
		background-color: red;
	}

	.toast-warning {
		background-color: #f39c12;
	}

	@media (max-width: 767px) {
		/* display on top center */
		.toasts-wrapper {
			left: 50%;
			transform: translateX(-50%);
			top: 0;
			gap: 5px;

			width: 100%;

			height: 0px;
		}
		.toast-container {
			max-width: 100%;
		}
	}
</style>
