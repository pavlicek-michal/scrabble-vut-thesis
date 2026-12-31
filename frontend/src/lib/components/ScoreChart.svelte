<script lang="ts">
	// The score of both players during the game, or their chances to win. Works as a map of the game, a click goes to the move.
	type Props = {
		/** [player, opponent] after 0, 1, 2... moves. */
		scores: [number, number][];
		/** The same in percent, null until they are known. */
		chances: [number, number][] | null;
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
	let { scores, chances, mine, mistakes, position, names, describe, onselect }: Props = $props();

	const HEIGHT = 124;
	const LEFT = 6;
	const RIGHT = 58; // room for the final values
	const LABEL = 18;

	let width = $state(340);
	let hovered: number | null = $state(null);

	let showChances = $state(false);
	const values = $derived((showChances && chances) || scores);
	const inPercent = $derived(values === chances);
	const unit = $derived(inPercent ? '\u00a0%' : '');

	const total = $derived(scores.length - 1);
	const high = $derived(inPercent ? 100 : Math.max(30, ...scores.flat()));
	const x = (move: number) => LEFT + (move / Math.max(1, total)) * (width - RIGHT - LEFT);
	const y = (score: number) => HEIGHT - 8 - (Math.max(0, score) / high) * (HEIGHT - 20);

	/** Who the line belongs to: 0 is the player, 1 the opponent. */
	const line = (who: 0 | 1) =>
		values.map((score, i) => `${i ? 'L' : 'M'}${x(i)} ${y(score[who])}`).join('');
	const final = $derived(values.at(-1)!);
	/** Heights of the final scores, kept apart when the game was close. */
	const labels = $derived.by(() => {
		const [me, them] = [y(final[0]), y(final[1])];
		const push = Math.max(0, LABEL - Math.abs(me - them)) / 2;
		const up = me <= them ? -push : push;
		// neither may leave the chart
		const shift = Math.min(0, HEIGHT - 8 - Math.max(me + up, them - up));
		return [me + up + shift, them - up + shift];
	});

	/** A finger slides over the chart. Unlike a mouse it makes no click after that. */
	let sliding = false;
	/** The finger was lifted, the tooltip stays to be read. */
	let kept = $state(false);
	/** The move whose tooltip stayed there before the finger came. */
	let read: number | null = null;
	let chart: HTMLElement | undefined;
	const TIP = 240;

	function pointermove(event: PointerEvent) {
		if (!total) return;
		if (event.type === 'pointerdown') {
			read = kept ? hovered : null;
			leave();
		}
		const move = moveAt(event);
		sliding ||= event.pointerType !== 'mouse' && hovered !== null && move !== hovered;
		hovered = move;
	}

	function pointerup(event: PointerEvent) {
		if (event.pointerType === 'mouse') return;
		if (sliding) kept = true;
		else leave();
		// the page was only scrolled, which doesn't close the tooltip
		if (event.type === 'pointercancel' && !kept && read !== null) {
			hovered = read;
			kept = true;
		}
	}

	/** A finger that set off sideways doesn't scroll the page any more, wherever it goes. */
	function holdPage(svg: SVGSVGElement) {
		let start = { x: 0, y: 0 };
		const listeners = new AbortController();
		const options = { passive: false, signal: listeners.signal };
		const place = ({ touches }: TouchEvent) => ({ x: touches[0]!.clientX, y: touches[0]!.clientY });
		svg.addEventListener('touchstart', (event) => (start = place(event)), options);
		svg.addEventListener(
			'touchmove',
			(event) => {
				const { x, y } = place(event);
				const [across, down] = [Math.abs(x - start.x), Math.abs(y - start.y)];
				if (hovered !== null && across > 5 && across > down) sliding = true;
				if (sliding && event.cancelable) event.preventDefault();
			},
			options
		);
		return () => listeners.abort();
	}

	function leave() {
		hovered = null;
		sliding = kept = false;
	}

	/** The move whose result is the closest to the pointer. */
	function moveAt(event: PointerEvent | MouseEvent): number {
		const box = (event.currentTarget as Element).getBoundingClientRect();
		const part = (event.clientX - box.left - LEFT) / (width - RIGHT - LEFT);
		return Math.min(total - 1, Math.max(0, Math.round(part * total) - 1));
	}
</script>

<!-- a tap elsewhere, scrolling doesn't get to pointerup -->
<svelte:window
	onpointerup={(event) => {
		if (!chart?.contains(event.target as Node)) leave();
	}}
/>

{#snippet move(index: number, kind: string)}
	{const who = $derived(mine[index] ? 0 : 1)}
	<g class={[kind, who ? 'them' : 'me']}>
		<line x1={x(index + 1)} x2={x(index + 1)} y1="0" y2={HEIGHT} />
		<circle cx={x(index + 1)} cy={y(values[index + 1]![who])} r="6" />
	</g>
{/snippet}

<div class="segments">
	<button aria-pressed={!showChances} onclick={() => (showChances = false)}>Body</button>
	<button aria-pressed={showChances} disabled={!chances} onclick={() => (showChances = true)}>
		Šance na výhru
	</button>
</div>
<div class="chart" bind:this={chart} bind:clientWidth={width}>
	<!-- moves are also available in the list and by the arrow keys -->
	<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
	<svg
		{width}
		height={HEIGHT}
		role="img"
		aria-label="{inPercent
			? 'Šance na výhru'
			: 'Body'} během hry, na konci {names[0]} {final[0]}{unit}, {names[1]} {final[1]}{unit}"
		{@attach holdPage}
		onpointerdown={pointermove}
		onpointermove={pointermove}
		onpointerup={pointerup}
		onpointercancel={pointerup}
		onpointerleave={(event) => event.pointerType === 'mouse' && leave()}
		onclick={(event) => total && onselect(moveAt(event))}
	>
		{#if inPercent}<line class="half" x1={LEFT} x2={width - RIGHT} y1={y(50)} y2={y(50)} />{/if}
		<path class="them" d={line(1)} />
		<path class="me" d={line(0)} />
		{#each mistakes as index (index)}
			<circle class="mistake" cx={x(index + 1)} cy={y(values[index + 1]![0])} r="4.5" />
		{/each}
		{#if position < total}{@render move(position, 'current')}{/if}
		{#if hovered !== null && hovered < total && hovered !== position}
			{@render move(hovered, 'hovered')}
		{/if}
		{#each labels as height, who (who)}
			<text
				class={who ? 'them' : 'me'}
				x={width - RIGHT + 8}
				y={height}
				dominant-baseline="central"
			>
				{final[who]}{unit}
			</text>
		{/each}
	</svg>
	{#if hovered !== null && hovered >= 0 && hovered < total}
		<div
			class="tip"
			style:left="{Math.min(Math.max(x(hovered + 1), TIP / 2), width - TIP / 2)}px"
			style:max-width="{TIP}px"
		>
			<span class={mine[hovered] ? 'me' : 'them'}><i></i>{names[mine[hovered] ? 0 : 1]}</span>
			<b>{describe(hovered)}</b>
			<span>{inPercent ? 'šance' : 'stav'} {values[hovered + 1]!.join(' : ')}{unit}</span>
			{#if kept}
				<button
					onclick={() => {
						const move = hovered!;
						leave();
						onselect(move);
					}}
				>
					Zobrazit tah
				</button>
			{/if}
		</div>
	{/if}
</div>
<div class="legend">
	<span class="me"><i></i>{names[0]}</span>
	<span class="them"><i></i>{names[1]}</span>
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
		color: var(--ink-soft);
		font-size: 0.85rem;
	}
	.segments {
		margin-bottom: 10px;
		font-size: 0.9rem;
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
	svg .half {
		stroke: var(--line);
	}
	.hovered line {
		stroke-dasharray: 3 3;
	}
	text {
		fill: var(--color);
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}
	.tip {
		position: absolute;
		bottom: 100%; /* below it would be under the finger */
		z-index: 3;
		display: grid;
		width: max-content;
		padding: 0.4rem 0.75rem;
		translate: -50% -6px;
		border-radius: var(--radius);
		background-color: var(--surface);
		box-shadow: 0 4px 20px rgb(0 0 0 / 0.25);
		font-size: 0.95rem;
		line-height: 1.35;
		pointer-events: none;
	}
	.tip button {
		min-height: 40px;
		margin-top: 0.3rem;
		border: 0;
		border-radius: var(--radius);
		background-color: var(--soft);
		font-weight: 600;
		pointer-events: auto;
	}
</style>
