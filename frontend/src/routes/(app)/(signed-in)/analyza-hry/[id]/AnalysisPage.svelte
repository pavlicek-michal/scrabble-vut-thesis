<script lang="ts">
	import { api, errorText } from '#lib/api.ts';
	import GameBoard, { type BoardTile } from '#lib/components/GameBoard.svelte';
	import Icon, { type IconName } from '#lib/components/Icon.svelte';
	import Scoreboard from '#lib/components/Scoreboard.svelte';
	import Stage from '#lib/components/Stage.svelte';
	import TileWord from '#lib/components/TileWord.svelte';
	import { grade, review, type Review } from '#lib/game/review.ts';
	import { boardAfter, coordinates } from '#lib/game/rules.ts';
	import { count, describeMove, plainWord, playerName } from '#lib/text.ts';
	import { showToast } from '#lib/toasts.svelte.ts';
	import type { Candidate, Game } from '#lib/types.ts';
	import { onMount, untrack } from 'svelte';
	import { SvelteMap } from 'svelte/reactivity';

	let { game }: { game: Game } = $props();

	const total = $derived(game.moves.length);
	/** How many moves are on the board. The next one is being judged. */
	let position = $state(0);
	let deep = $state(false);
	/** Best moves by the position. */
	const quick = new SvelteMap<number, Candidate[]>();
	const thorough = new SvelteMap<number, Candidate[]>();
	/** A move chosen in the table; otherwise the played one is shown. */
	let chosen = $state.raw<Candidate | null>(null);

	const candidates = $derived((deep ? thorough : quick).get(position));
	const played = $derived(game.moves.slice(0, position));
	const next = $derived(game.moves[position]);
	const shown = $derived(chosen ?? (next?.type === 'play' ? next : null));
	const tiles: BoardTile[] = $derived([
		...boardAfter(played).values(),
		...(shown?.tiles ?? []).map((tile) => ({ ...tile, kind: chosen ? 'try' : 'new' }) as BoardTile)
	]);
	const startedByMe = $derived(game.moves[0]?.mine ?? true);
	const myTurn = $derived((position % 2 === 0) === startedByMe);

	const reviews: (Review | null)[] = $derived(
		game.moves.map((move, index) => {
			const found = quick.get(index);
			return found ? review(move, found) : null;
		})
	);
	const current = $derived(next && candidates ? review(next, candidates) : null);
	const summary = $derived.by(() => {
		const mine = reviews.filter((review, i) => review && game.moves[i]?.mine) as Review[];
		const loss = mine.reduce((sum, { loss }) => sum + loss, 0) / mine.length;
		return {
			moves: mine.length,
			best: mine.filter(({ loss }) => grade(loss) === 'best').length,
			loss: number(loss)
		};
	});

	function number(value: number): string {
		return value.toLocaleString('cs', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
	}

	function side(mine: boolean) {
		const turn = myTurn === mine && position < total;
		const upcoming = game.moves.slice(position).find((move) => move.mine === mine);
		const score = played.reduce(
			(sum, move) => sum + (move.type === 'play' && move.mine === mine ? move.points : 0),
			0
		);
		const player = mine ? game.me : game.opponent;
		return {
			...player,
			// the last position includes the points for the letters left on the racks
			score: position === total ? player.score : score,
			active: turn,
			gain: turn && shown ? ('score' in shown ? shown.score : shown.points) : null,
			rack: upcoming?.rack ?? (mine ? game.rack : (game.opponentRack ?? ''))
		};
	}
	const me = $derived(side(true));
	const opponent = $derived(side(false));

	function go(to: number) {
		position = Math.max(0, Math.min(total, to));
		chosen = null;
	}

	// the quick analysis of the whole game, one position after another
	onMount(() => {
		const controller = new AbortController();
		(async () => {
			for (let i = 0; i <= total; i++) {
				if (!quick.has(i)) quick.set(i, await api.analyse(game.id, i, false, controller.signal));
			}
		})().catch((error) => {
			if (!controller.signal.aborted) showToast(errorText(error), 'error');
		});
		return () => controller.abort();
	});

	// the deep one is slow, so only the position on the board
	$effect(() => {
		const at = position;
		if (!deep || untrack(() => thorough.has(at))) return;
		const controller = new AbortController();
		api.analyse(game.id, at, true, controller.signal).then(
			(found) => thorough.set(at, found),
			(error) => {
				if (controller.signal.aborted) return;
				deep = false;
				showToast(errorText(error), 'error');
			}
		);
		return () => controller.abort();
	});

	function onkeydown(event: KeyboardEvent) {
		if (event.key === 'ArrowLeft') go(position - 1);
		else if (event.key === 'ArrowRight') go(position + 1);
		else return;
		event.preventDefault();
	}

	/** Keeps the current move visible in the list. */
	function follow(active: boolean) {
		return (row: HTMLElement) => {
			const list = row.parentElement!;
			if (!active) return;
			const top = row.offsetTop - list.offsetTop;
			if (top < list.scrollTop || top + row.offsetHeight > list.scrollTop + list.clientHeight) {
				list.scrollTop = top - list.clientHeight / 2;
			}
		};
	}

	const GRADES = { best: 'nejlepší tah', good: 'dobrý tah', weak: 'slabší tah', bad: 'chyba' };
	const METHODS = { static: '', monteCarlo: 'simulace', alphaBeta: 'propočet' };
</script>

<svelte:window {onkeydown} />
<svelte:head><title>Rozbor hry – Skrebl</title></svelte:head>

{#snippet step(to: number, label: string, icon: IconName)}
	<button
		class="button"
		onclick={() => go(to)}
		disabled={position === Math.max(0, Math.min(total, to))}
		aria-label={label}
		title={label}
	>
		<Icon name={icon} />
	</button>
{/snippet}

<Stage controlsHeight="116px">
	{#snippet score()}
		<Scoreboard {me} {opponent} />
	{/snippet}

	{#snippet board()}
		<GameBoard {tiles} />
	{/snippet}

	{#snippet controls()}
		<div class="racks">
			{#each [me, opponent] as player, index (index)}
				<div class={['rack', { waiting: !player.active }]}>
					<span>{playerName(player)}</span>
					<TileWord word={player.rack} size="min(34px, 6.3cqi)" />
				</div>
			{/each}
		</div>
		<div class="steps">
			{@render step(0, 'Na začátek', 'first')}
			{@render step(position - 1, 'Předchozí tah', 'previous')}
			<p id="current-move">{position < total ? `Tah ${position + 1} z ${total}` : 'Konec hry'}</p>
			{@render step(position + 1, 'Další tah', 'next')}
			{@render step(total, 'Na konec', 'last')}
		</div>
	{/snippet}

	{#snippet side()}
		<section class="judgement">
			{#if next}
				<h2>{playerName(next.mine ? game.me : game.opponent)}: {describeMove(next)}</h2>
				{#if current}
					<p>
						<span class={['grade', grade(current.loss)]}>{GRADES[grade(current.loss)]}</span>
						{#if grade(current.loss) !== 'best'}
							ztráta {current.played || next.type === 'pass' ? '' : 'aspoň '}{number(current.loss)} proti
							<b>{plainWord(current.best.word)}</b>
						{/if}
					</p>
				{/if}
			{:else}
				<h2>Shrnutí</h2>
				{#if summary.moves}
					<p>
						Nejlepší možný tah u tebe: <b>{summary.best} z {summary.moves}</b>. Průměrná ztráta na
						tah: <b>{summary.loss}</b>.
					</p>
				{/if}
			{/if}
		</section>

		{#if next}
			<section class="best">
				<div class="heading">
					<h2>Nejlepší tahy</h2>
					<label title="Zkouší i odpovědi soupeře. Trvá to několik sekund až minutu.">
						<input type="checkbox" bind:checked={deep} onchange={() => (chosen = null)} /> důkladně
					</label>
				</div>
				{#if !candidates}
					<p class="loading">Počítám…</p>
				{:else if candidates.length === 0}
					<p>Z těchto písmen nejde složit žádné slovo.</p>
				{:else}
					<div class="table">
						<table>
							<thead>
								<tr>
									<th>Slovo</th>
									<th class="number">Body</th>
									<th class="number" title="Body a cena písmen, která zůstanou">Hodnota</th>
									<th>Zůstane</th>
								</tr>
							</thead>
							<tbody>
								{#each candidates as move, index (index)}
									<tr
										class={{ chosen: chosen === move, played: current?.played === move }}
										onclick={() => (chosen = chosen === move ? null : move)}
									>
										<td>
											<button class="table-word">{plainWord(move.word)}</button>
											<small>{coordinates(move)}</small>
										</td>
										<td class="number">{move.score}</td>
										<td class="number" title={METHODS[move.method]}>{number(move.value)}</td>
										<td>{move.leave.replaceAll('*', '★')}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{/if}
			</section>
		{/if}

		<section class="moves">
			<h2>{count(total, 'tah', 'tahy', 'tahů')}</h2>
			<div class="list">
				{#each game.moves as move, index (index)}
					{const reviewed = $derived(reviews[index])}
					<button
						class={['move', { mine: move.mine, active: position === index }]}
						onclick={() => go(index)}
						{@attach follow(position === index)}
					>
						<span class="order">{index + 1}</span>
						<span class="what">
							{move.type === 'play' ? plainWord(move.word) : describeMove(move)}
						</span>
						<span class="number">{move.type === 'play' ? move.points : ''}</span>
						<span class={['loss', reviewed && grade(reviewed.loss)]}>
							{#if reviewed}
								{#if grade(reviewed.loss) === 'best'}
									<Icon name="check" /><span class="visually-hidden">nejlepší tah</span>
								{:else}
									−{number(reviewed.loss)}
								{/if}
							{/if}
						</span>
					</button>
				{/each}
			</div>
		</section>
	{/snippet}
</Stage>

<style>
	.racks {
		container-type: inline-size;
		display: flex;
		justify-content: space-between;
		gap: 10px;
	}
	.rack {
		display: grid;
		gap: 2px;
		font-size: 0.85rem;
		font-weight: 600;
	}
	.rack:last-child {
		justify-items: end;
	}
	.waiting {
		opacity: 0.55;
	}
	.steps {
		display: grid;
		grid-template-columns: 52px 52px 1fr 52px 52px;
		align-items: center;
		gap: 8px;
		width: min(100%, 460px);
		margin-inline: auto;
	}
	.steps .button {
		padding: 0;
	}
	#current-move {
		font-weight: 600;
		text-align: center;
	}

	.judgement {
		min-height: 3.8rem;
	}
	.grade {
		padding: 0.1em 0.6em;
		border-radius: var(--radius);
		background-color: var(--loss);
		color: #fff;
		font-weight: 600;
	}
	.best {
		--loss: var(--tile);
	}
	.good {
		--loss: light-dark(#4b6350, #56755d);
	}
	.weak {
		--loss: #a85100;
	}
	.bad {
		--loss: #c4262c;
	}

	section.best,
	.moves {
		display: flex;
		flex: 1 1 0;
		flex-direction: column;
		gap: 0.4rem;
		min-height: 0;
	}
	.heading {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
	}
	.table,
	.list {
		position: relative;
		overflow-y: auto;
		scrollbar-width: thin;
	}
	table {
		width: 100%;
		border-collapse: collapse;
	}
	th {
		position: sticky;
		top: 0;
		background-color: var(--page);
		color: var(--ink-soft);
		font-size: 0.8rem;
		font-weight: 600;
		text-align: left;
	}
	td,
	th {
		padding: 0.15rem 0.4rem;
	}
	tbody tr {
		cursor: pointer;
	}
	tbody tr:hover {
		background-color: var(--sunken);
	}
	tr.played {
		box-shadow: inset 4px 0 0 var(--opponent);
	}
	tbody tr.chosen {
		background-color: var(--trial);
		color: #fff;
	}
	.chosen small {
		color: inherit;
	}
	.number {
		font-variant-numeric: tabular-nums;
		text-align: right;
	}
	.table-word {
		padding: 0;
		border: 0;
		background: none;
		font: 700 1.05rem var(--display);
	}
	small {
		color: var(--ink-soft);
	}

	.list {
		display: grid;
		align-content: start;
	}
	.move {
		display: grid;
		grid-template-columns: 1.6rem minmax(0, 1fr) 2.2rem 4rem;
		align-items: center;
		gap: 0.5rem;
		padding: 0.2rem 0.5rem;
		border: 0;
		border-left: 4px solid var(--opponent);
		background: none;
		text-align: left;
	}
	.move.mine {
		border-left-color: var(--tile);
	}
	.move:hover {
		background-color: var(--sunken);
	}
	.move.active {
		background-color: color-mix(in oklab, var(--page), var(--trial) 28%);
	}
	.order {
		color: var(--ink-soft);
		font-size: 0.8rem;
	}
	.what {
		overflow: hidden;
		font: 700 1.05rem/1.4 var(--display);
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.loss {
		display: grid;
		justify-content: end;
		font-size: 0.9rem;
		font-variant-numeric: tabular-nums;
	}
	.loss.best {
		color: var(--link);
	}
	.loss.weak {
		color: light-dark(#a85100, #ffb066);
	}
	.loss.bad {
		color: var(--error);
		font-weight: 700;
	}
	@media (max-width: 899px) {
		.table,
		.list {
			max-height: 20rem;
		}
		section.best,
		.moves {
			flex: none;
		}
	}
</style>
