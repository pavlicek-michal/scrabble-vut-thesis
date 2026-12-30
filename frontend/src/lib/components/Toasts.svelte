<script lang="ts">
	import { fly } from 'svelte/transition';
	import { removeToast, toasts } from '#lib/toasts.svelte.ts';
</script>

<div class="toasts" role="status">
	{#each toasts as toast (toast.id)}
		<button
			class={toast.type}
			transition:fly={{ y: 30, duration: 200 }}
			onclick={() => removeToast(toast.id)}
		>
			{toast.message}
		</button>
	{/each}
</div>

<style>
	.toasts {
		position: fixed;
		bottom: 20px;
		left: 50%;
		z-index: 2000;
		display: grid;
		justify-items: center;
		gap: 8px;
		width: max-content;
		max-width: calc(100vw - 24px);
		translate: -50%;
	}
	button {
		padding: 0.7rem 1.2rem;
		border: 0;
		border-radius: var(--radius);
		background-color: #14291a;
		box-shadow: 0 6px 24px rgb(0 0 0 / 0.35);
		color: #fff;
		font-weight: 600;
	}
	.error {
		background-color: #b3191f;
	}
</style>
