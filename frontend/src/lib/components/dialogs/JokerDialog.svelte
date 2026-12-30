<script lang="ts">
	import Dialog from './Dialog.svelte';

	type Props = { onchoose: (letter: string) => void; onclose: () => void };
	let { onchoose, onclose }: Props = $props();

	const LETTERS = [...'AÁBCČDĎEÉĚFGHIÍJKLMNŇOÓPQRŘSŠTŤUÚŮVWXYÝZŽ'];

	function keydown(event: KeyboardEvent) {
		const letter = event.key.toUpperCase();
		if (LETTERS.includes(letter) && !event.ctrlKey && !event.metaKey) onchoose(letter);
	}
</script>

<svelte:window onkeydown={keydown} />

<Dialog title="Co má žolík znamenat?" {onclose}>
	<div class="letters">
		{#each LETTERS as letter (letter)}
			<button onclick={() => onchoose(letter)}>{letter}</button>
		{/each}
	</div>
	<div class="buttons">
		<button class="button" onclick={onclose}>Vrátit žolíka</button>
	</div>
</Dialog>

<style>
	.letters {
		display: grid;
		grid-template-columns: repeat(7, 1fr);
		gap: 6px;
	}
	.letters button {
		aspect-ratio: 1;
		padding: 0;
		border: 0;
		border-radius: var(--radius);
		background-color: var(--tile);
		box-shadow: inset 0 -4px 0 var(--tile-edge);
		color: #fff;
		font: 700 1.6rem/1 var(--display);
	}
	.letters button:hover {
		background-color: var(--trial);
		box-shadow: inset 0 -4px 0 #153f88;
	}
</style>
