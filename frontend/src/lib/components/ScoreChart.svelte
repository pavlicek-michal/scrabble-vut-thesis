<script lang="ts">
	// The score of both players during the game. Works as a map of the game, a click goes to the move.
	type Props = {
		/** [player, opponent] after 0, 1, 2... moves. */
		scores: [number, number][];
		/** Who played each move. */
		mine: boolean[];
		/** The player's moves worth attention. */
		mistakes: number[];
		/** Index of the shown move; the number of moves is the end of the game. */
		position: number;
		names: [me: string, opponent: string];
		/** What happened in a move, for the tooltip. */
		describe: (move: number) => string;
		onselect: (move: number) => void;
	};
	let { scores, mine, mistakes, position, names, describe, onselect }: Props = $props();

	const HEIGHT = 124;
	const LEFT = 6;
	const RIGHT = 46; // room for the final scores
	const LABEL = 18;

	let width = $state(340);
	let hovered: number | null = $state(null);

	const total = $derived(scores.length - 1);
	const high = $derived(Math.max(30, ...scores.flat()));
	const x = (move: number) => LEFT + (move / Math.max(1, total)) * (width - RIGHT - LEFT);
	const y = (score: number) => HEIGHT - 8 - (Math.max(0, score) / high) * (HEIGHT - 20);

	/** Who the line belongs to: 0 is the player, 1 the opponent. */
	const line = (who: 0 | 1) =>
		scores.map((score, i) => `${i ? 'L' : 'M'}${x(i)} ${y(score[who])}`).join('');
	const final = $derived(scores.at(-1)!);
	/** Heights of the final scores, kept apart when the game was close. */
	const labels = $derived.by(() => {
		const [me, them] = [y(final[0]), y(final[1])];
		const push = Math.max(0, LABEL - Math.abs(me - them)) / 2;
		const up = me <= them ? -push : push;
		// neither may leave the chart
		const shift = Math.min(0, HEIGHT - 8 - Math.max(me + up, them - up));
		return [me + up + shift, them - up + shift];
	});

	/** The move whose result is the closest to the pointer. */
	function moveAt(event: PointerEvent | MouseEvent): number {
		const box = (event.currentTarget as Element).getBoundingClientRect();
		const part = (event.clientX - box.left - LEFT) / (width - RIGHT - LEFT);
		return Math.min(total - 1, Math.max(0, Math.round(part * total) - 1));
	}
</script>

{#snippet move(index: number, kind: string)}
	{const who = $derived(mine[index] ? 0 : 1)}
	<g class={[kind, who ? 'them' : 'me']}>
		<line x1={x(index + 1)} x2={x(index + 1)} y1="0" y2={HEIGHT} />
		<circle cx={x(index + 1)} cy={y(scores[index + 1]![who])} r="6" />
	</g>
{/snippet}

<div class="legend">
	<span class="me"><i></i>{names[0]}</span>
	<span class="them"><i></i>{names[1]}</span>
	{#if mistakes.length}<span class="mistake"><i></i>velká ztráta</span>{/if}
</div>
<div class="chart" bind:clientWidth={width}>
	<!-- moves are also available in the list and by the arrow keys -->
	<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
	<svg
		{width}
		height={HEIGHT}
		role="img"
		aria-label="Body během hry, na konci {names[0]} {final[0]}, {names[1]} {final[1]}"
		onpointermove={(event) => (hovered = moveAt(event))}
		onpointerleave={() => (hovered = null)}
		onclick={(event) => total && onselect(moveAt(event))}
	>
		<path class="them" d={line(1)} />
		<path class="me" d={line(0)} />
		{#each mistakes as index (index)}
			<circle class="mistake" cx={x(index + 1)} cy={y(scores[index + 1]![0])} r="4.5" />
		{/each}
		{#if position < total}{@render move(position, 'current')}{/if}
		{#if hovered !== null && hovered < total && hovered !== position}
			{@render move(hovered, 'hovered')}
		{/if}
		{#each labels as height, who (who)}
			<text x={width - RIGHT + 8} y={height} dominant-baseline="central">{final[who]}</text>
		{/each}
	</svg>
	{#if hovered !== null && hovered >= 0 && hovered < total}
		<div class="tip" style:left="{Math.min(Math.max(x(hovered + 1), 100), width - 100)}px">
			<span class={mine[hovered] ? 'me' : 'them'}><i></i>{names[mine[hovered] ? 0 : 1]}</span>
			<b>{describe(hovered)}</b>
			<span>stav {scores[hovered + 1]!.join(' : ')}</span>
		</div>
	{/if}
</div>

<style>
	.me {
		--color: var(--me);
	}
	.them {
		--color: var(--them);
	}
	.mistake {
		--color: var(--bad);
	}
	.legend {
		display: flex;
		flex-wrap: wrap;
		gap: 0 1rem;
		font-size: 0.85rem;
		font-weight: 600;
	}
	i {
		display: inline-block;
		width: 14px;
		height: 4px;
		margin-right: 0.4em;
		border-radius: 2px;
		background-color: var(--color);
		vertical-align: middle;
	}
	.mistake i {
		width: 9px;
		height: 9px;
		border-radius: 50%;
	}
	.chart {
		position: relative;
		min-width: 0;
	}
	svg {
		display: block;
		cursor: pointer;
		touch-action: pan-y;
	}
	path {
		fill: none;
		stroke: var(--color);
		stroke-width: 2.5;
		stroke-linejoin: round;
	}
	circle {
		fill: var(--color);
		stroke: var(--surface);
		stroke-width: 2;
	}
	svg line {
		stroke: var(--ink-soft);
		stroke-width: 1.5;
	}
	.hovered line {
		stroke-dasharray: 3 3;
	}
	text {
		fill: var(--ink);
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}
	.tip {
		position: absolute;
		top: 100%;
		z-index: 3;
		display: grid;
		width: max-content;
		max-width: 200px;
		padding: 0.3rem 0.6rem;
		translate: -50% 10px;
		border: 2px solid var(--line);
		border-radius: var(--radius);
		background-color: var(--surface);
		font-size: 0.85rem;
		line-height: 1.35;
		pointer-events: none;
	}
</style>
