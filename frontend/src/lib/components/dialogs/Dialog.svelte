<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		title: string;
		children: Snippet;
		/** Called when the dialog is closed in any way, including Escape and a click outside. */
		onclose: () => void;
	};
	let { title, children, onclose }: Props = $props();
	const id = $props.id();
</script>

<!-- Mounted only while open. -->
<dialog
	aria-labelledby={id}
	{@attach (dialog) => dialog.showModal()}
	{onclose}
	onpointerdown={(event) => {
		if (event.target === event.currentTarget) event.currentTarget.close();
	}}
>
	<div class="content">
		<h2 {id}>{title}</h2>
		{@render children()}
	</div>
</dialog>

<style>
	dialog {
		width: min(420px, calc(100vw - 24px));
		max-height: calc(100svh - 24px);
		padding: 0;
		border: 0;
		border-radius: var(--radius);
		background-color: var(--surface);
		color: var(--ink);
		box-shadow: 0 20px 60px rgb(0 0 0 / 0.45);
	}
	dialog::backdrop {
		background-color: rgb(6 21 9 / 0.6);
	}
	.content {
		display: grid;
		gap: 0.9rem;
		padding: 1.4rem;
	}
	h2 {
		font-size: 1.7rem;
	}
	.content :global(.buttons) {
		display: grid;
		gap: 0.6rem;
		margin-top: 0.3rem;
	}
</style>
