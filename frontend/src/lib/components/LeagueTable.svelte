<script lang="ts">
	// Who is how good in a league
	import type { Standing } from '#lib/types.ts';

	let { players }: { players: Standing[] } = $props();

	const draws = $derived(players.some((player) => player.drawn));
	const played = (player: Standing) => player.won + player.drawn + player.lost > 0;
</script>

<table>
	<thead>
		<tr>
			<th class="name">Hráč</th>
			<th>Výhry</th>
			{#if draws}<th>Remízy</th>{/if}
			<th>Prohry</th>
			<th title="Průměr bodů na hru">Průměr</th>
		</tr>
	</thead>
	<tbody>
		{#each players as player, index (player.nickname)}
			<tr class={{ me: player.me }}>
				<td class="name"><span>{index + 1}.</span> {player.nickname}</td>
				<td class="won">{player.won}</td>
				{#if draws}<td>{player.drawn}</td>{/if}
				<td>{player.lost}</td>
				<td>{played(player) ? Math.round(player.average) : '–'}</td>
			</tr>
		{/each}
	</tbody>
</table>

<style>
	table {
		width: 100%;
		table-layout: fixed;
		border-collapse: collapse;
		font-variant-numeric: tabular-nums;
	}
	th {
		width: 4.2rem;
		padding: 0 0 0.3rem;
		color: var(--ink-soft);
		font-size: 0.85rem;
		font-weight: 400;
	}
	td {
		padding: 0.35rem 0;
		text-align: center;
	}
	.name {
		width: auto;
		overflow: hidden;
		text-align: left;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	td.name {
		font-weight: 600;
	}
	.name span {
		color: var(--ink-soft);
		font-weight: 400;
	}
	.won {
		font-weight: 700;
	}
	.me td.name {
		color: var(--me);
	}
	@media (max-width: 400px) {
		th {
			width: 3.5rem;
		}
	}
</style>
