<script lang="ts">
	import { goto } from '$app/navigation';
	import { api, errorText } from '#lib/api.ts';
	import GameBoard, { type BoardTile } from '#lib/components/GameBoard.svelte';
	import Icon, { type IconName } from '#lib/components/Icon.svelte';
	import ScoreChart from '#lib/components/ScoreChart.svelte';
	import Scoreboard from '#lib/components/Scoreboard.svelte';
	import Stage from '#lib/components/Stage.svelte';
	import TileWord from '#lib/components/TileWord.svelte';
	import {
		byHarm,
		chanceLost,
		chances,
		explain,
		grade,
		lossOf,
		percent,
		pointsOf,
		review,
		scores,
		usesAll,
		type Review
	} from '#lib/game/review.ts';
	import { rematch, rematchLabel } from '#lib/game/rematch.ts';
	import { endSeen } from '#lib/game/session.svelte.ts';
	import { isOffline } from '#lib/load.ts';
	import { boardAfter, coordinates } from '#lib/game/rules.ts';
	import { count, describeMove, moveName, playerName, points } from '#lib/text.ts';
	import { showToast } from '#lib/toasts.svelte.ts';
	import type { Candidate, Game, SavedAnalysis } from '#lib/types.ts';
	import { onMount, tick, untrack } from 'svelte';
	import { SvelteMap } from 'svelte/reactivity';

	let { game, saved }: { game: Game; saved: SavedAnalysis[] } = $props();

	const CHECKED = 8;
	/** The player has stopped at a move after this many milliseconds. */
	const STOP = 500;
	const RETRY = 4000;

	const total = $derived(game.moves.length);
	/** How many moves are on the board. The next one is being judged. The end is the overview. */
	let position = $state(untrack(() => game.moves.length));
	/** The position on the board is being analysed thoroughly. */
	let refining = $state(false);
	/** Best moves by the position. */
	const quick = new SvelteMap(known(false));
	const thorough = new SvelteMap(known(true));
	/** What was found at an earlier visit. */
	function known(deep: boolean) {
		const found = untrack(() => saved).filter((analysis) => analysis.deep === deep);
		return found.map(({ position, candidates }) => [position, candidates] as const);
	}
	/** A move chosen in the table; otherwise the played one is shown. */
	let chosen = $state.raw<Candidate | null>(null);

	const played = $derived(game.moves.slice(0, position));
	/** With an empty bag even the quick search computes everything till the end. */
	const endgame = $derived(100 - boardAfter(played).size <= 14);

	const candidates = $derived(thorough.get(position) ?? quick.get(position));
	const next = $derived(game.moves[position]);
	const shown = $derived(chosen ?? (next?.type === 'play' ? next : null));
	const tiles: BoardTile[] = $derived([
		...boardAfter(played).values(),
		...(shown?.type === 'play' ? shown.tiles : []).map(
			(tile) => ({ ...tile, kind: chosen ? 'try' : 'new' }) as BoardTile
		)
	]);
	const startedByMe = $derived(game.moves[0]?.mine ?? true);
	const myTurn = $derived(next?.mine ?? (position % 2 === 0) === startedByMe);

	const reviews = $derived(
		game.moves.map((_, index) => review(thorough.get(index) ?? quick.get(index) ?? []))
	);
	/** The best bingo of every position, if there was any. */
	const bingos = $derived(
		game.moves.map((move, index) =>
			move.type === 'resign'
				? undefined
				: (thorough.get(index)?.find(usesAll) ?? quick.get(index)?.find(usesAll))
		)
	);
	/** Those that the player didn't see. */
	const missed = $derived(
		game.moves.flatMap((move, index) => {
			const bingo = bingos[index];
			return move.mine && bingo && !usesAll(move) ? [{ index, move, bingo }] : [];
		})
	);
	/** The missed bingo of the shown position, unless it is offered as the best move. */
	const overlooked = $derived.by(() => {
		const bingo = bingos[position];
		if (!bingo || !next || usesAll(next) || (current && isSame(current.best, bingo))) return null;
		return bingo;
	});
	const simulated = $derived(candidates?.[0]?.method === 'simulation');
	const current = $derived(next && candidates ? review(candidates) : null);
	const ready = $derived(quick.size >= total);

	/** The biggest mistakes of the player, the most harmful first. */
	const mistakes = (reviews: (Review | null)[]) =>
		reviews
			.flatMap((review, index) =>
				review && game.moves[index]!.mine && ['weak', 'bad'].includes(grade(review))
					? [{ index, review }]
					: []
			)
			.toSorted((a, b) => byHarm(a.review, b.review));
	const moments = $derived(mistakes(reviews).slice(0, 4));
	/** The quick analysis is sometimes wrong, so the moves that look worst are checked thoroughly. */
	let checking = $state(false);

	function statistics(mine: boolean) {
		const judged = reviews.filter(
			(review, i) => review && game.moves[i]!.mine === mine
		) as Review[];
		const plays = game.moves.flatMap((move) =>
			move.type === 'play' && move.mine === mine ? [move.points] : []
		);
		const average = (values: number[]) =>
			values.length ? number(values.reduce((a, b) => a + b, 0) / values.length) : '–';
		const used = game.moves.filter((move) => move.mine === mine && usesAll(move)).length;
		const possible = game.moves.filter(
			(move, i) => move.mine === mine && (usesAll(move) || bingos[i])
		).length;
		return {
			best: `${judged.filter((review) => grade(review) === 'best').length} z ${judged.length}`,
			points: average(plays),
			top: plays.length ? String(Math.max(...plays)) : '–',
			bingos: possible ? `${used} z ${possible}` : '–'
		};
	}
	const statisticRows = $derived.by(() => {
		const [mine, theirs] = [statistics(true), statistics(false)];
		return (
			[
				['best', 'nejlepších tahů'],
				['points', 'bodů za slovo'],
				['top', 'nejvíc za slovo'],
				['bingos', 'zahraných bing']
			] as const
		).map(([key, name]) => ({ name, mine: mine[key], theirs: theirs[key] }));
	});

	const progress = $derived(scores(game.moves, [game.me.score, game.opponent.score]));

	const progressOfChances = $derived(
		ready
			? chances(
					game,
					game.moves.map((_, index) => thorough.get(index) ?? quick.get(index))
				)
			: null
	);

	function number(value: number): string {
		return value.toLocaleString('cs', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
	}

	const WON = { won: true, lost: false, draw: null };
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
			active: position === total ? game.result?.outcome === (mine ? 'won' : 'lost') : turn,
			tag:
				position === total
					? WON[game.result?.outcome ?? 'draw'] === mine
						? 'výhra'
						: ''
					: turn
						? 'na tahu'
						: '',
			gain: turn && shown?.type === 'play' ? shown.points : null,
			rack: upcoming?.rack ?? (mine ? game.rack : (game.opponentRack ?? ''))
		};
	}
	const me = $derived(side(true));
	const opponent = $derived(side(false));

	/** Waits as long as the server is away, for example while the phone is locked. */
	async function analyse(at: number, deep: boolean, signal: AbortSignal): Promise<Candidate[]> {
		for (;;) {
			try {
				return await api.analyse(game.id, at, deep, signal);
			} catch (error) {
				if (signal.aborted || !isOffline(error)) throw error;
				await new Promise((resolve) => setTimeout(resolve, RETRY));
				if (signal.aborted) throw error;
			}
		}
	}

	function go(to: number) {
		position = Math.max(0, Math.min(total, to));
		chosen = null;
	}

	/** On a phone the list is far below the board. Safari gives up a smooth scroll when the page changes. */
	async function open(move: number, shown: Candidate | null = null) {
		go(move);
		chosen = shown;
		await tick();
		scrollTo({ top: 0, behavior: 'instant' });
	}

	// the quick analysis of the whole game, one position after another
	onMount(() => endSeen(game.id));
	onMount(() => {
		const controller = new AbortController();
		(async () => {
			for (let i = 0; i < total; i++) {
				if (!quick.has(i)) quick.set(i, await analyse(i, false, controller.signal));
			}
			checking = true;
			// only by the quick one, so that the next visit has nothing new to check
			const suspicious = mistakes(game.moves.map((_, i) => review(quick.get(i) ?? [])));
			for (const { index: i } of suspicious.slice(0, CHECKED)) {
				const exact = ['exact', 'search'].includes(quick.get(i)?.[0]?.method ?? '');
				if (exact || thorough.has(i)) continue;
				thorough.set(i, await analyse(i, true, controller.signal));
			}
			checking = false;
		})().catch((error) => {
			checking = false;
			if (!controller.signal.aborted) showToast(errorText(error), 'error');
		});
		return () => controller.abort();
	});

	// the deep one is slow, so only a position where the player stops
	$effect(() => {
		const at = position;
		if (!ready || checking || at === total || endgame || untrack(() => thorough.has(at))) return;
		const controller = new AbortController();
		const timer = setTimeout(async () => {
			refining = true;
			try {
				const found = await api.analyse(game.id, at, true, controller.signal);
				thorough.set(at, found);
				// the same move stays on the board
				if (chosen) chosen = found.find((move) => isSame(move, chosen!)) ?? chosen;
			} catch {
				// the quick one is still there
			} finally {
				if (!controller.signal.aborted) refining = false;
			}
		}, STOP);
		return () => {
			clearTimeout(timer);
			controller.abort();
			refining = false;
		};
	});

	function isSame(a: Candidate, b: Candidate): boolean {
		if (a.type === 'play') {
			const places = [a.row === (b as typeof a).row, a.col === (b as typeof a).col];
			return b.type === 'play' && a.word === b.word && places.every(Boolean);
		}
		return a.type === b.type && a.leave === b.leave;
	}

	let starting = $state(false);
	async function playAgain() {
		if (starting) return;
		starting = true;
		try {
			await goto(await rematch(game));
		} catch (error) {
			showToast(errorText(error), 'error');
		} finally {
			starting = false;
		}
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.key === 'ArrowLeft') go(position - 1);
		else if (event.key === 'ArrowRight') go(position + 1);
		else return;
		event.preventDefault();
	}

	const GRADES = { best: 'nejlepší tah', good: 'dobrý tah', weak: 'slabší tah', bad: 'chyba' };
</script>

<svelte:window {onkeydown} />
<svelte:head>
	<title>
		Rozbor: {playerName(game.opponent)}
		{game.me.score} : {game.opponent.score} – Slovosled
	</title>
</svelte:head>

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

{#snippet option(
	label: string,
	word: string,
	score: number | null,
	active: boolean,
	onclick: () => void
)}
	<button
		class={['option', label === 'zahráno' ? 'was' : 'could', { active }]}
		aria-pressed={active}
		{onclick}
	>
		<small>{label}</small>
		<b>{word}</b>
		<span>{score === null ? '' : points(score)}</span>
	</button>
{/snippet}

<Stage controlsHeight="60px">
	{#snippet score()}
		<Scoreboard {me} {opponent} back="/seznam-her" />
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
	{/snippet}

	{#snippet side()}
		<div class="steps">
			{@render step(position - 1, 'Předchozí tah', 'previous')}
			<p>
				<span id="current-move">
					{position < total ? `Tah ${position + 1} z ${total}` : 'Konec hry'}
				</span>
				{#if position < total}
					<button class="overview" onclick={() => go(total)}>Přehled hry</button>
				{/if}
			</p>
			{@render step(position + 1, 'Další tah', 'next')}
		</div>
		<section class={['panel chart', { judging: next }]}>
			<ScoreChart
				scores={progress}
				chances={progressOfChances}
				mine={game.moves.map((move) => move.mine)}
				mistakes={moments.map(({ index }) => index)}
				{position}
				names={[playerName(game.me), playerName(game.opponent)]}
				describe={(move) => describeMove(game.moves[move]!)}
				onselect={(move) => open(move)}
			/>
		</section>

		{#if next}
			<section class="panel judgement">
				<div class="heading">
					<h2>{next.mine ? 'Tvůj tah' : `Hraje ${playerName(game.opponent)}`}</h2>
					{#if current}
						<span class={['grade', grade(current)]}>{GRADES[grade(current)]}</span>
					{/if}
				</div>
				{@render option(
					'zahráno',
					moveName(next),
					next.type === 'play' ? next.points : null,
					chosen === null,
					() => (chosen = null)
				)}
				{#if overlooked}
					{const bingo = $derived(overlooked)}
					{@render option(
						'bingo',
						moveName(bingo),
						pointsOf(bingo),
						chosen !== null && isSame(chosen, bingo),
						() => (chosen = bingo)
					)}
				{/if}
				{#if current && grade(current) !== 'best'}
					{const { best } = $derived(current)}
					{@render option('nejlepší', moveName(best), pointsOf(best), chosen === best, () => {
						chosen = best;
					})}
					<p>{explain(current)}</p>
				{:else if candidates && !current && next.type === 'exchange'}
					<p>Nevím, která písmena šla pryč, takže výměnu neposoudím.</p>
				{/if}
			</section>

			<section class="best">
				<div class="heading">
					<h2>Co šlo zahrát</h2>
					{#if refining}<small class="loading">Zpřesňuji…</small>{/if}
				</div>
				{#if !candidates}
					<p class="loading">Počítám…</p>
				{:else if candidates.length === 0}
					<p>Z těchto písmen nejde složit žádné slovo.</p>
				{:else}
					<div class="table panel">
						<table class={{ simulated }}>
							<thead>
								<tr>
									<th>Slovo</th>
									<th class="number">Body</th>
									<th class="leave">Zůstane</th>
									{#if simulated}<th class="number">Výhra</th>{/if}
									<th class="number">Ztráta</th>
								</tr>
							</thead>
							<tbody>
								{#each candidates as move, index (index)}
									{const loss = $derived(lossOf(candidates[0]!, move))}
									<tr
										class={{ chosen: chosen === move, played: move.played }}
										onclick={() => (chosen = chosen === move ? null : move)}
									>
										<td>
											<button class="table-word">{moveName(move)}</button>
											<small>
												{#if move.played}
													zahráno
												{:else if move.type === 'play'}
													{coordinates(move)}
												{/if}
											</small>
											{#if usesAll(move)}<small class="bingo">bingo</small>{/if}
										</td>
										<td class="number">{pointsOf(move)}</td>
										<td class="leave">{move.leave.replaceAll('*', '★')}</td>
										{#if simulated}<td class="number">{percent(move.chance ?? 0)}</td>{/if}
										<td class="number">{loss && (endgame ? loss : number(loss))}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{/if}
			</section>
		{:else}
			<section class="panel">
				<table class="statistics">
					<tbody>
						{#each statisticRows as { name, mine, theirs } (name)}
							<tr><td>{ready ? mine : '…'}</td><th>{name}</th><td>{ready ? theirs : '…'}</td></tr>
						{/each}
					</tbody>
				</table>
			</section>

			{#if ready && missed.length}
				<section class="moments missed">
					<div class="heading">
						<h2>Přehlédnutá binga</h2>
						<b>{missed.length}</b>
					</div>
					<div class="panel rows">
						{#each missed as { index, move, bingo } (index)}
							<button class="moment" onclick={() => open(index, bingo)}>
								<span class="order">{index + 1}.</span>
								<span class="change">
									{moveName(bingo)}
									{#if bingo.type === 'play'}<small>{coordinates(bingo)}</small>{/if}
									<small class="effect">
										zahráno {moveName(move)}{move.type === 'play' ? `, ${points(move.points)}` : ''}
									</small>
								</span>
								<span class="loss">{points(pointsOf(bingo))}</span>
							</button>
						{/each}
					</div>
				</section>
			{/if}

			<section class="moments">
				<h2>Kde šlo získat víc</h2>
				{#if !ready}
					<p class="loading">
						Procházím hru, {count(quick.size, 'tah', 'tahy', 'tahů')} z {total}…
					</p>
				{:else if checking}
					<p class="loading">Ověřuji největší chyby…</p>
				{:else if moments.length === 0}
					<p>Žádný tvůj tah nebyl o moc horší než ten nejlepší.</p>
				{:else}
					<div class="panel rows">
						{#each moments as { index, review } (index)}
							{const move = $derived(game.moves[index]!)}
							{const effect = $derived(chanceLost(review))}
							<button class="moment" onclick={() => open(index)}>
								<span class="order">{index + 1}.</span>
								<span class="change">
									{moveName(move)}
									<small>místo</small>
									{moveName(review.best)}
									{#if effect}<small class="effect">{effect}</small>{/if}
								</span>
								<span class={['loss', grade(review)]}>
									<small>ztráta</small>
									{number(review.loss)}
								</span>
							</button>
						{/each}
					</div>
				{/if}
			</section>

			<div class="after">
				<button class="button primary" onclick={() => go(0)}>Projít hru</button>
				<button class="button" onclick={playAgain} disabled={starting}>{rematchLabel(game)}</button>
			</div>

			<details class="panel">
				<summary>{count(total, 'tah', 'tahy', 'tahů')}</summary>
				{#each game.moves as move, index (index)}
					{const reviewed = $derived(reviews[index])}
					<button class={['move', { mine: move.mine }]} onclick={() => open(index)}>
						<span class="order">{index + 1}.</span>
						<span class="what">
							{moveName(move)}
							{#if usesAll(move) || bingos[index]}
								<small class="bingo">{usesAll(move) ? 'bingo' : 'šlo bingo'}</small>
							{/if}
						</span>
						<span class="number">{move.type === 'play' ? move.points : ''}</span>
						<span class={['loss', reviewed && grade(reviewed)]}>
							{#if reviewed}
								{#if grade(reviewed) === 'best'}
									<Icon name="check" /><span class="visually-hidden">nejlepší tah</span>
								{:else}
									<span><small>ztráta</small> {number(reviewed.loss)}</span>
								{/if}
							{/if}
						</span>
					</button>
				{/each}
			</details>
		{/if}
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
		grid-template-columns: 64px 1fr 64px;
		align-items: center;
		gap: 8px;
	}
	.steps .button {
		padding: 0;
	}
	.steps p {
		display: grid;
		justify-items: center;
		line-height: 1.3;
	}
	#current-move {
		font-weight: 700;
	}
	.overview {
		padding: 0;
		border: 0;
		background: none;
		color: var(--link);
		font-size: 0.9rem;
		text-decoration: underline;
		text-underline-offset: 0.2em;
	}

	.panel {
		border-radius: 14px;
		background-color: var(--surface);
	}
	.chart {
		padding: 10px;
	}
	h2 {
		font-size: 1.2rem;
	}
	.heading {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}
	.judgement {
		display: grid;
		gap: 0.4rem;
		padding: 0.7rem 0.8rem;
	}
	.judgement p {
		font-size: 0.95rem;
	}
	.best {
		--loss: var(--tile);
	}
	.good {
		--loss: var(--good);
	}
	.weak {
		--loss: var(--weak);
	}
	.bad {
		--loss: var(--bad);
	}
	.grade {
		padding: 0 0.6em;
		border-radius: 4px;
		background-color: var(--loss);
		color: #fff;
		font-weight: 600;
	}

	/* the two moves to compare, the active one is on the board in the same colour */
	.option {
		--color: var(--opponent);
		display: grid;
		grid-template-columns: 4.6rem minmax(0, 1fr) auto;
		align-items: baseline;
		gap: 0.5rem;
		padding: 0.4rem 0.7rem;
		border: 2px solid transparent;
		border-radius: 8px;
		background-color: var(--sunken);
		text-align: left;
	}
	.option.could {
		--color: var(--trial);
	}
	.option.active {
		border-color: var(--color);
		background-color: color-mix(in oklab, var(--surface), var(--color) 16%);
	}
	.option b,
	.change,
	.what {
		overflow: hidden;
		font: 700 1.1rem/1.4 var(--display);
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	section.best {
		display: flex;
		flex: 1 1 0;
		flex-direction: column;
		gap: 0.4rem;
		min-height: 150px;
	}
	.table {
		overflow-y: auto;
		scrollbar-width: thin;
	}
	table {
		width: 100%;
		border-collapse: collapse;
	}
	.table th {
		position: sticky;
		top: 0;
		z-index: 1;
		background-color: var(--surface);
		color: var(--ink-soft);
		font-size: 0.8rem;
		font-weight: 600;
		text-align: left;
	}
	.table td,
	.table th {
		padding: 0.2rem 0.6rem;
	}
	.table tbody tr {
		border-top: 1px solid var(--line);
		cursor: pointer;
	}
	.table tbody tr:hover {
		background-color: var(--sunken);
	}
	tr.played {
		box-shadow: inset 5px 0 0 var(--opponent);
	}
	.table tbody tr.chosen {
		background-color: var(--trial);
		color: #fff;
	}
	.chosen small,
	.chosen .leave {
		color: inherit;
	}
	.table .number,
	.number {
		font-variant-numeric: tabular-nums;
		text-align: right;
	}
	.leave,
	small {
		color: var(--ink-soft);
	}
	/* all the letters of the rack at once */
	.bingo {
		padding: 0 0.4em;
		border: 1px solid var(--line);
		border-radius: 4px;
		font: 0.8rem/1.4 var(--body);
		white-space: nowrap;
	}
	.what .bingo {
		display: block;
		width: fit-content;
	}
	.table-word {
		padding: 0;
		border: 0;
		background: none;
		font: 700 1.05rem var(--display);
	}

	/* a column for each player, right below their score */
	.statistics {
		table-layout: fixed;
	}
	.statistics tr + tr {
		border-top: 1px solid var(--line);
	}
	.statistics td {
		padding: 0.25rem;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
		text-align: center;
	}
	.statistics th {
		width: 42%;
		color: var(--ink-soft);
		font-size: 0.9rem;
		font-weight: 400;
	}

	.after {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 10px;
	}
	.moments {
		display: grid;
		gap: 0.4rem;
	}
	.rows,
	details {
		overflow: hidden;
	}
	/* the column scrolls instead of squeezing them */
	.panel,
	.moments {
		flex: none;
	}
	.table.panel {
		flex: 0 1 auto;
	}
	.moment,
	.move {
		display: grid;
		grid-template-columns: 1.8rem minmax(0, 1fr) auto;
		align-items: baseline;
		gap: 0.4rem;
		width: 100%;
		padding: 0.35rem 0.8rem;
		border: 0;
		border-top: 1px solid var(--line);
		background: none;
		text-align: left;
	}
	.moment:first-child {
		border-top: 0;
	}
	.moment:hover,
	.move:hover {
		background-color: var(--sunken);
	}
	.move {
		grid-template-columns: 1.8rem minmax(0, 1fr) 2.2rem 5.6rem;
		align-items: center;
		box-shadow: inset 4px 0 0 var(--opponent);
	}
	.move.mine {
		box-shadow: inset 4px 0 0 var(--tile);
	}
	.change .effect {
		display: block;
	}
	.change small {
		font: 0.85rem var(--body);
	}
	.order {
		color: var(--ink-soft);
		font-size: 0.85rem;
		font-variant-numeric: tabular-nums;
	}
	.loss {
		text-align: right;
		white-space: nowrap;
		font-variant-numeric: tabular-nums;
	}
	.loss.best {
		color: var(--link);
	}
	.loss.weak {
		color: var(--them);
	}
	.loss.bad {
		color: var(--error);
		font-weight: 700;
	}
	summary {
		padding: 0.5rem 0.8rem;
	}
	@media (max-width: 899px) {
		/* the chance to win says more */
		.simulated .leave {
			display: none;
		}
		/* what is being judged is right below the board */
		.judging {
			order: 1;
		}
		.judging ~ section.best {
			order: 2;
		}
		.table {
			max-height: 20rem;
		}
		section.best {
			flex: none;
		}
	}
</style>
