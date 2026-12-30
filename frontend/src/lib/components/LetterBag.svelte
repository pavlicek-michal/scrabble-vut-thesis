<script lang="ts">
	// How many letters are left in the bag and, when opened, all tiles the player hasn't seen yet
	import { LETTER_VALUES } from '#lib/game/rules.ts';
	import { changeSettings, settings } from '#lib/settings.svelte.ts';
	import type { Game } from '#lib/types.ts';

	let { game }: { game: Game } = $props();

	const inBag = $derived(game.bagCount);
	const atOpponent = $derived(game.result ? 0 : game.unseen.length - game.bagCount);

	/** The unseen letters by alphabet, jokers last; the same ones together: ['AAA', 'Á', 'BB'] */
	const groups = $derived(
		[...Object.keys(LETTER_VALUES).toSorted((a, b) => a.localeCompare(b, 'cs')), '*']
			.map((letter) => [...game.unseen].filter((other) => other === letter))
			.filter((group) => group.length)
	);
</script>

<details
	open={settings.letters}
	ontoggle={(event) => changeSettings({ letters: event.currentTarget.open })}
>
	<summary>
		<span>Zbývající písmena</span>
		<span class="bag"><b>{game.bagCount}</b> ve vaku</span>
	</summary>
	<div class="content">
		<p>
			{#if !atOpponent}
				Tahle písmena zbyla.
			{:else if inBag}
				Tahle písmena ještě můžou přijít: {inBag} je ve vaku, {atOpponent} má soupeř.
			{:else}
				Vak je prázdný. Tahle písmena má soupeř:
			{/if}
		</p>
		<ul>
			{#each groups as group (group[0])}
				<li aria-label="{group[0] === '*' ? 'žolík' : group[0]}, {group.length}×">
					{#each group as letter, index (index)}
						<span class={['mini', { joker: letter === '*' }]}>{letter === '*' ? '★' : letter}</span>
					{/each}
				</li>
			{/each}
		</ul>
	</div>
</details>

<style>
	details {
		flex: none;
		border: 2px solid var(--line);
		border-radius: var(--radius);
		background-color: var(--surface);
	}
	summary {
		display: flex;
		justify-content: space-between;
		padding: 0.55rem 0.9rem;
		cursor: pointer;
		font-weight: 600;
		list-style: none;
	}
	summary::-webkit-details-marker {
		display: none;
	}
	summary > span:first-child::before {
		content: '';
		display: inline-block;
		width: 0.45em;
		height: 0.45em;
		margin: 0 0.6em 0.15em 0.1em;
		border: solid currentColor;
		border-width: 0 2px 2px 0;
		rotate: -45deg;
	}
	details[open] summary > span:first-child::before {
		rotate: 45deg;
	}
	.bag {
		color: var(--ink-soft);
		font-weight: 400;
	}
	.bag b {
		color: var(--ink);
	}
	.content {
		padding: 0 0.9rem 0.8rem;
	}
	p {
		color: var(--ink-soft);
		font-size: 0.9rem;
	}
	ul {
		display: flex;
		flex-wrap: wrap;
		gap: 5px 9px;
		margin: 0.6rem 0 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: flex;
		gap: 2px;
	}
	.mini {
		display: grid;
		place-items: center;
		width: 21px;
		height: 23px;
		padding-bottom: 2px;
		border-radius: 3px;
		background-color: var(--tile);
		box-shadow: inset 0 -3px 0 var(--tile-edge);
		color: #fff;
		font: 700 0.88rem/1 var(--display);
	}
	.joker {
		color: #ffd361;
	}
</style>
