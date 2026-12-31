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
	tabindex="-1"
	{@attach (dialog) => {
		dialog.showModal();
		// not the first button, Enter would press it by mistake
		dialog.focus();
	}}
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
		border-radius: 18px;
		background-color: var(--surface);
		color: var(--ink);
		box-shadow: 0 20px 60px rgb(0 0 0 / 0.4);
		animation: appear 0.22s cubic-bezier(0.2, 0.8, 0.2, 1);
	}
	dialog:focus {
		outline: none;
	}
	dialog::backdrop {
		background-color: rgb(6 21 9 / 0.5);
	}
	.content {
		display: grid;
		gap: 0.9rem;
		padding: 1.5rem;
	}
	h2 {
		font-size: 1.6rem;
	}
	.content :global(.buttons) {
		display: grid;
		gap: 0.6rem;
		margin-top: 0.3rem;
	}
	@keyframes appear {
		from {
			translate: 0 24px;
			opacity: 0;
		}
	}
	/* on a phone it slides from below, close to the thumb */
	@media (max-width: 560px) and (min-height: 480px) {
		dialog {
			width: 100%;
			max-width: none;
			margin-bottom: 0;
			border-radius: 18px 18px 0 0;
		}
		.content {
			padding: 1.4rem 1rem max(1.2rem, env(safe-area-inset-bottom));
		}
		@keyframes appear {
			from {
				translate: 0 100%;
			}
		}
	}
</style>
