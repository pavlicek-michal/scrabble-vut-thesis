<script lang="ts">
	import { goto, refreshAll } from '$app/navigation';
	import { ApiError, errorText } from '#lib/api.ts';
	import Dialog from '#lib/components/dialogs/Dialog.svelte';
	import ConfirmDialog from '#lib/components/dialogs/ConfirmDialog.svelte';
	import ExchangeDialog from '#lib/components/dialogs/ExchangeDialog.svelte';
	import GameOverDialog from '#lib/components/dialogs/GameOverDialog.svelte';
	import JokerDialog from '#lib/components/dialogs/JokerDialog.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import DraggableTile from '#lib/components/DraggableTile.svelte';
	import GameBoard, { type BoardTile } from '#lib/components/GameBoard.svelte';
	import LetterBag from '#lib/components/LetterBag.svelte';
	import MoveHistory from '#lib/components/MoveHistory.svelte';
	import Rack from '#lib/components/Rack.svelte';
	import SavedPlays from '#lib/components/SavedPlays.svelte';
	import Scoreboard from '#lib/components/Scoreboard.svelte';
	import Stage from '#lib/components/Stage.svelte';
	import { moveTiles } from '#lib/game/motion.ts';
	import type { RackTile } from '#lib/game/rack.ts';
	import { boardAfter, key, LETTER_VALUES, wordText } from '#lib/game/rules.ts';
	import { rematch, rematchLabel } from '#lib/game/rematch.ts';
	import { GameSession, wasRunning } from '#lib/game/session.svelte.ts';
	import { BoardZoom } from '#lib/game/zoom.svelte.ts';
	import { closeNotifications, refreshBadge } from '#lib/notifications.svelte.ts';
	import { playSound } from '#lib/sound.ts';
	import { describeMove, gameTitle, plainWord, playerName, points } from '#lib/text.ts';
	import { showToast } from '#lib/toasts.svelte.ts';
	import type { Game } from '#lib/types.ts';
	import { onMount, untrack } from 'svelte';

	let { game }: { game: Game } = $props();

	const session = untrack(() => new GameSession(game, onOpponentMove));
	const zoom = new BoardZoom(removeCursor);
	const online = $derived(session.game.difficulty === null);
	const last = $derived(session.game.moves.at(-1));

	const held = $derived.by(() => {
		const tile = session.canLay && session.tiles.find((tile) => tile.id === session.selected);
		return tile ? { letter: tile.chosen ?? tile.letter, joker: tile.letter === '*' } : null;
	});

	let dialog: 'more' | 'resign' | 'skip' | 'exchange' | null = $state(null);
	/** Id of the joker that is getting its letter. */
	let joker: number | null = $state(null);
	// a game that was over the last time too starts with the board
	let resultSeen = $state(untrack(() => game.result !== null && !wasRunning(game.id)));
	let wrong = $state(false);
	let marked: number[] = $state.raw([]);

	/** Number of the older move that the player is looking at, from 1. */
	let past: number | null = $state(null);
	const pastMove = $derived(past === null ? undefined : session.game.moves[past - 1]);
	/** The board with the word and the bonuses that it got. */
	const pastTiles: BoardTile[] = $derived([
		...boardAfter(session.game.moves.slice(0, (past ?? 1) - 1)).values(),
		...(pastMove?.type === 'play' ? pastMove.tiles : []).map(
			(tile) => ({ ...tile, kind: 'new', bonus: true }) as const
		)
	]);
	const presentTiles: BoardTile[] = $derived(
		[...session.board].map(([square, tile]) => ({
			...tile,
			kind: session.highlighted.includes(square) ? 'new' : 'placed'
		}))
	);

	function lookAt(number: number) {
		if (number === past) return void (past = null);
		past = Math.min(Math.max(number, 1), session.game.moves.length);
		showWholeBoard();
		// on a phone the list is below the board
		scrollTo({ top: 0, behavior: 'smooth' });
	}

	onMount(() => session.connect());

	// derived, because the server sends the game also when nothing has changed
	const moveCount = $derived(session.game.moves.length);
	// a new move is seen on the whole board, unless the player is just laying a word
	$effect(() => {
		void moveCount;
		untrack(() => {
			past = null;
			if (!session.laid.length && zoom.zoomed) showWholeBoard();
		});
	});
	$effect(() => {
		const { cursor } = session;
		if (cursor) untrack(() => zoom.follow(key(cursor.row, cursor.col)));
	});
	// what the notification said is on the screen now
	$effect(() => {
		void moveCount;
		const close = () => void (document.hidden || closeNotifications(game.id));
		close();
		document.addEventListener('visibilitychange', close);
		return () => document.removeEventListener('visibilitychange', close);
	});
	const waiting = $derived(online && session.game.yourTurn);
	$effect(() => {
		void waiting;
		void refreshBadge();
	});
	$effect(() => {
		if (!session.displaced) return;
		session.displaced = false;
		showToast('Soupeř položil slovo přes tvoje připravené políčko.');
	});
	// leads to the page for signing in and back
	$effect(() => {
		if (session.signedOut) void refreshAll();
	});
	$effect(() => session.checkWords());
	$effect(() => session.save());

	$effect(() => {
		const outcome = session.game.result?.outcome;
		if (outcome && !untrack(() => resultSeen)) playSound(outcome === 'won' ? 'won' : 'lost');
	});

	function onOpponentMove() {
		if (session.game.result) return;
		playSound('turn');
	}

	/** The opponent hasn't played for so long that the game can be ended. */
	let claimable = $state(false);
	$effect(() => {
		const { claimIn } = session.game;
		claimable = false;
		if (claimIn === null) return;
		const timer = setTimeout(() => (claimable = true), claimIn * 1000);
		return () => clearTimeout(timer);
	});

	async function play() {
		if (await session.play()) return;
		wrong = true;
		setTimeout(() => (wrong = false), 500);
	}

	async function savePlay() {
		const { laid, attempt } = session;
		await moveTiles(() => session.savePlay());
		showWholeBoard();
		// on a phone the list is out of sight
		if (laid.length && attempt && matchMedia('(max-width: 899px)').matches) {
			showToast(`${wordText(attempt.words[0]!)} za ${attempt.points} čeká pod deskou.`);
		}
	}

	/** A saved word is going to the board, which can be out of sight. */
	function showLaid() {
		past = null;
		showWholeBoard();
		scrollTo({ top: 0, behavior: 'smooth' });
	}

	let starting = $state(false);
	/** Why another game couldn't start. */
	let refused: string | null = $state(null);
	async function playAgain() {
		if (starting) return;
		starting = true;
		refused = null;
		try {
			await goto(await rematch(session.game));
		} catch (error) {
			refused = errorText(error);
			if (resultSeen) showToast(refused, 'error'); // the dialog is closed
		} finally {
			starting = false;
		}
	}

	let hinting = $state(false);
	/** What to do when no word is good, and the number of moves when it was said. */
	let advice: { text: string; moves: number } | null = $state.raw(null);

	async function hint() {
		dialog = null;
		hinting = true;
		const move = await session.hint();
		hinting = false;
		// on a phone the button is below the board
		scrollTo({ top: 0, behavior: 'smooth' });
		const moves = session.game.moves.length;
		if (move?.type === 'exchange') {
			const letters = [...(move.letters ?? '')].map((letter) =>
				letter === '*' ? 'žolík' : letter
			);
			advice = { text: `Rada: vyměň ${letters.join(', ')}.`, moves };
		} else if (move?.type === 'pass') {
			advice = { text: 'Rada: vynech tah, žádné slovo složit nejde.', moves };
		}
	}

	/** Without a letter the joker goes back to the rack. */
	function closeJoker(letter: string | null) {
		if (joker === null) return;
		if (letter) session.chooseLetter(joker, letter);
		else session.takeBack(joker);
		joker = null;
	}

	/** The player has finished laying letters, so the cursor goes away too. */
	function showWholeBoard() {
		zoom.out();
		removeCursor();
	}

	function removeCursor() {
		session.cursor = session.selected = null;
	}

	function onsquare(row: number, col: number) {
		if (!zoom.zoomed && zoom.useful) {
			zoom.toSquare(key(row, col));
			if (session.selected !== null) return; // now the square can be chosen precisely
		}
		let laid: number | null = null;
		void moveTiles(() => (laid = session.chooseSquare(row, col)));
		if (laid !== null && session.tiles.find((tile) => tile.id === laid)?.letter === '*') {
			joker = laid;
		}
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.ctrlKey || event.metaKey || event.altKey) return;
		if (document.querySelector('dialog[open]')) return;
		if (past !== null) {
			if (event.key === 'ArrowLeft' && past > 1) lookAt(past - 1);
			else if (event.key === 'ArrowRight' && past < moveCount) lookAt(past + 1);
			else if (event.key === 'Escape') past = null;
			else return;
			return event.preventDefault();
		}
		if (!session.canLay) return;
		const onControl = (event.target as Element).closest('a, button, input');
		const letter = event.key.toUpperCase();
		switch (event.key) {
			case 'ArrowLeft':
			case 'ArrowRight':
				session.moveCursor('horizontal', event.key === 'ArrowRight' ? 1 : -1);
				break;
			case 'ArrowUp':
			case 'ArrowDown':
				session.moveCursor('vertical', event.key === 'ArrowDown' ? 1 : -1);
				break;
			case 'Backspace':
				session.erase();
				break;
			case 'Escape':
				if (session.laid.length) void moveTiles(() => session.takeBackAll());
				else session.cursor = session.selected = null;
				break;
			case ' ':
			case 'Enter':
				if (onControl) return; // presses the button
				if (event.key === ' ') session.turnCursor();
				else if (session.canPlay && session.playable) void play();
				break;
			default:
				if (!(letter in LETTER_VALUES) || !session.cursor) return;
				session.type(letter, event.shiftKey);
		}
		event.preventDefault();
	}

	const wrongWords = $derived(
		session.wrongWords.length && !session.lifted
			? new ApiError(422, 'invalid_words', session.wrongWords.map(wordText)).text
			: null
	);

	const status = $derived.by(() => {
		const { opponent, moves, result, yourTurn } = session.game;
		const name = playerName(opponent);
		if (pastMove) return `${pastMove.mine ? 'Ty' : name}: ${describeMove(pastMove)}.`;
		if (session.lifted) return '';
		if (session.error) return session.error;
		if (result) {
			return { won: 'Výhra!', lost: 'Prohra.', draw: 'Remíza.' }[result.outcome];
		}
		if (!session.connected) return 'Spojení se přerušilo, obnovuji ho…';
		if (session.sending) return session.sending === 'play' ? 'Ověřuji slovo…' : 'Odesílám…';
		const news = last && !last.mine ? `${name}: ${describeMove(last)}. Jsi na tahu.` : null;
		// a word prepared in advance mustn't hide what the opponent did
		if (yourTurn && session.unread && session.laid.length && news) return news;
		if (!yourTurn && session.laid.length && (wrongWords || session.attempt)) {
			return wrongWords ?? `Připraveno za ${points(session.attempt!.points)}. Teď hraje ${name}.`;
		}
		if (!yourTurn)
			return last ? `Tvůj tah: ${describeMove(last)}. Hraje ${name}.` : `Začíná ${name}.`;
		if (session.laid.length) {
			if (wrongWords) return wrongWords;
			return session.attempt === null
				? moves.some((move) => move.type === 'play')
					? 'Písmena musí ležet v jedné řadě a navazovat na desku.'
					: 'První slovo musí vést přes střed desky.'
				: `Tohle slovo je za ${points(session.attempt.points)}.`;
		}
		if (zoom.zoomed && session.selected !== null) return 'Ťukni na políčko pro písmeno.';
		if (zoom.zoomed && session.cursor) return 'Teď ťukej na písmena.';
		if (advice?.moves === moves.length) return advice.text;
		if (news) return news;
		return 'Začínáš. První slovo musí vést přes střed desky.';
	});

	/** Marks who is on turn, or who has won, and what the last word brought. */
	function highlight(mine: boolean) {
		const { result, yourTurn } = session.game;
		if (result) {
			const active = result.outcome === (mine ? 'won' : 'lost');
			return { active, tag: active ? 'výhra' : '' };
		}
		const active = yourTurn === mine;
		const gain = last?.mine === mine && last.type === 'play' ? last.points : null;
		return { active, tag: active ? 'na tahu' : '', gain };
	}

	const badge = $derived.by(() => {
		const end = session.laid.toSorted((a, b) => a.row - b.row || a.col - b.col).at(-1);
		if (!end || !session.attempt || session.lifted) return null;
		const state = session.wrongWords.length ? 'wrong' : session.confirmed ? 'right' : undefined;
		return { row: end.row, col: end.col, points: session.attempt.points, state } as const;
	});

	const closeDialog = () => (dialog = null);
	/** It closes also when another dialog takes its place. */
	const closeMore = () => {
		if (dialog === 'more') dialog = null;
	};
</script>

<svelte:window {onkeydown} />

<svelte:head><title>{gameTitle(session.game)}</title></svelte:head>

{#snippet draggable(tile: RackTile)}
	<DraggableTile
		{session}
		{zoom}
		{tile}
		wrong={wrong && tile.square !== null}
		onjoker={(id) => (joker = id)}
	/>
{/snippet}

<Stage controlsHeight="188px">
	{#snippet score()}
		<Scoreboard
			me={{ ...session.game.me, ...highlight(true) }}
			opponent={{ ...session.game.opponent, ...highlight(false) }}
			thinking={!online && !session.game.result}
			back="/"
		/>
	{/snippet}

	{#snippet board()}
		<div class={['window', { zoomed: zoom.zoomed }]} {@attach zoom.attach}>
			<div>
				<GameBoard
					tiles={pastMove ? pastTiles : presentTiles}
					hovered={session.hoveredSquare}
					cursor={session.canLay && !pastMove ? session.cursor : null}
					marked={pastMove ? [] : marked}
					wrong={pastMove || session.lifted
						? []
						: session.wrongWords.flat().map((tile) => key(tile.row, tile.col))}
					badge={pastMove ? null : badge}
					held={pastMove ? null : held}
					onsquare={pastMove ? undefined : onsquare}
				>
					{#snippet empty(row, col)}
						{#each pastMove ? [] : session.tiles as tile (tile.id)}
							{#if tile.square && key(tile.square.row, tile.square.col) === key(row, col)}
								{@render draggable(tile)}
							{/if}
						{/each}
					{/snippet}
				</GameBoard>
			</div>
		</div>
	{/snippet}

	{#snippet controls()}
		<div class={['message', { zoomed: zoom.zoomed }]}>
			<p class={['status', { error: !pastMove && (session.error ?? wrongWords) }]} role="status">
				{status}
			</p>
			{#if zoom.zoomed}
				<button class="whole" onclick={showWholeBoard} aria-label="Ukázat celou desku">
					<Icon name="whole" />
				</button>
			{/if}
		</div>
		{#if past !== null && pastMove}
			<div class="past">
				<div class="steps">
					<button
						class="button"
						onclick={() => lookAt(past! - 1)}
						disabled={past === 1}
						aria-label="Předchozí tah"
					>
						<Icon name="previous" />
					</button>
					<b>Tah {past} z {moveCount}</b>
					<button
						class="button"
						onclick={() => lookAt(past! + 1)}
						disabled={past === moveCount}
						aria-label="Další tah"
					>
						<Icon name="next" />
					</button>
				</div>
				<div class="after">
					<button class="button primary" onclick={() => (past = null)}>Zpět do hry</button>
					{#if pastMove.type === 'play'}
						<a
							class="button"
							href="https://prirucka.ujc.cas.cz/?slovo={encodeURIComponent(
								plainWord(pastMove.word).toLowerCase()
							)}"
							target="_blank"
							rel="noopener noreferrer"
						>
							Najít v příručce
						</a>
					{/if}
				</div>
			</div>
		{:else if session.game.result}
			<div class="after">
				<button class="button primary" onclick={playAgain} disabled={starting}>
					{rematchLabel(session.game)}
				</button>
				<a class="button" href="/analyza-hry/{session.game.id}">Rozebrat hru</a>
			</div>
		{:else}
			<Rack
				{session}
				tile={draggable}
				onplay={play}
				onsave={savePlay}
				ondialog={(name) => (dialog = name)}
			/>
		{/if}
	{/snippet}

	{#snippet side()}
		{#if claimable}
			<div class="claim">
				<p>Soupeř dlouho nehraje. Můžeš dál čekat, nebo hru ukončit jako svou výhru.</p>
				<button class="button" onclick={() => session.claim()}>Ukončit výhrou</button>
			</div>
		{/if}
		<SavedPlays {session} onmark={(squares) => (marked = squares)} onlay={showLaid} />
		<MoveHistory
			game={session.game}
			onmark={(squares) => (marked = squares)}
			chosen={past}
			onchoose={lookAt}
		/>
		<LetterBag game={session.game} />
	{/snippet}
</Stage>

{#if dialog === 'more'}
	<Dialog title="Další možnosti" onclose={closeMore}>
		<div class="buttons">
			{#if !online}
				<button class="button" onclick={hint} disabled={!session.canPlay || hinting}>
					Poradit slovo
				</button>
			{/if}
			<button class="button" onclick={() => (dialog = 'skip')} disabled={!session.canPlay}>
				Vynechat tah
			</button>
			<button class="button resign" onclick={() => (dialog = 'resign')}>Vzdát hru</button>
		</div>
	</Dialog>
{:else if dialog === 'resign'}
	<ConfirmDialog
		title="Vzdát hru?"
		text="Hra skončí tvojí prohrou, i když vedeš."
		confirm="Vzdát hru"
		cancel="Hrát dál"
		danger
		onconfirm={() => session.send({ type: 'resign' })}
		onclose={closeDialog}
	/>
{:else if dialog === 'skip'}
	<ConfirmDialog
		title="Vynechat tah?"
		text="Nedostaneš žádné body a na tahu bude soupeř. Když nejde složit slovo, bývá lepší vyměnit písmena. Čtyři tahy po sobě bez slova hru ukončí."
		confirm="Vynechat tah"
		cancel="Zpět do hry"
		onconfirm={() => session.send({ type: 'pass' })}
		onclose={closeDialog}
	/>
{:else if dialog === 'exchange'}
	<ExchangeDialog
		tiles={session.tiles}
		bagCount={session.game.bagCount}
		onexchange={(letters) => session.send({ type: 'exchange', letters })}
		onclose={closeDialog}
	/>
{/if}

{#if joker !== null}
	<JokerDialog onchoose={(letter) => closeJoker(letter)} onclose={() => closeJoker(null)} />
{/if}

{#if session.game.result && !resultSeen}
	<GameOverDialog
		game={session.game}
		result={session.game.result}
		{starting}
		error={refused}
		onrematch={playAgain}
		onclose={() => (resultSeen = true)}
	/>
{/if}

<style>
	@media (max-width: 480px) {
		.message {
			height: 2.125rem;
		}
		.message .status {
			font-size: 0.95rem;
			line-height: 1.0625rem;
		}
	}
	.window {
		touch-action: pan-x pan-y; /* two fingers enlarge the board, not the page */
	}
	.window.zoomed {
		overscroll-behavior: contain;
		scrollbar-width: none;
		border-radius: 6px;
		box-shadow: 0 0 0 2px var(--board-edge); /* the frame of the board is out of sight */
	}
	.message {
		position: relative;
	}
	/* always room for two lines, so that a longer text doesn't move the letters below */
	@media (max-width: 899px), (pointer: coarse) {
		.message {
			display: grid;
			align-items: center;
			height: 2.5rem;
		}
		.message .status {
			display: -webkit-box;
			-webkit-box-orient: vertical;
			-webkit-line-clamp: 2;
			line-clamp: 2;
			min-height: 0;
			overflow: hidden;
			line-height: 1.25rem;
		}
	}
	.message.zoomed {
		padding-inline: 48px;
	}
	.whole {
		position: absolute;
		right: 0;
		top: 50%;
		translate: 0 -50%;
		display: grid;
		place-items: center;
		width: 44px;
		height: 36px;
		padding: 0;
		border: 0;
		border-radius: var(--radius);
		background-color: var(--soft);
		color: var(--ink);
	}
	.status {
		min-height: 1.5em;
		font-weight: 600;
		text-align: center;
	}
	.error {
		color: var(--error);
	}
	.after {
		display: flex;
		justify-content: center;
		gap: 10px;
	}
	.past {
		display: grid;
		align-content: center;
		gap: 10px;
		min-height: 123px; /* as the rack with buttons, so that the list doesn't move */
		width: min(100%, 26rem);
		margin-inline: auto;
	}
	.steps {
		display: grid;
		grid-template-columns: 64px 1fr 64px;
		align-items: center;
		text-align: center;
	}
	.steps .button {
		padding: 0;
	}
	.claim {
		display: grid;
		gap: 0.6rem;
		padding: 0.8rem 0.9rem;
		border-radius: 14px;
		background-color: var(--surface);
	}
	.resign {
		color: var(--error);
	}
</style>
