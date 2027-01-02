import { SvelteMap } from 'svelte/reactivity';
import { api, ApiError, errorText, openSocket } from '../api.ts';
import { playSound } from '../sound.ts';
import type { Action, Candidate, Direction, Game, Move, PlacedTile } from '../types.ts';
import {
	createTile,
	findTile,
	laidTiles,
	reorder,
	shuffle,
	updateRack,
	type RackTile
} from './rack.ts';
import { BOARD_SIZE, boardAfter, key, tryOut, wordText } from './rules.ts';

const MAX_RECONNECT_DELAY = 10_000;
/** How often the connection is checked, and how long the answer may take. */
const CHECK = 25_000;
const ANSWER = 6_000;
/** After this time in the background a phone may have dropped the connection without a word. */
const SHORT_BREAK = 3_000;

const TILES = 'tiles-';
const PLAYS = '-plays';

/** Removes what is remembered about the racks of all games. */
export function forgetTiles() {
	try {
		for (const name of Object.keys(localStorage)) {
			if (name.startsWith(TILES)) localStorage.removeItem(name);
		}
	} catch {
		// nothing could be saved either
	}
}

/** The player knows how the game ended. */
export function endSeen(gameId: string) {
	try {
		localStorage.removeItem(TILES + gameId);
		localStorage.removeItem(TILES + gameId + PLAYS);
	} catch {
		// nothing could be saved either
	}
}

/** Was the game still running when it was last open on this device? */
export function wasRunning(gameId: string): boolean {
	try {
		return localStorage.getItem(TILES + gameId) !== null;
	} catch {
		return false;
	}
}

/** A play that the player has put aside to compare it with others. */
export type SavedPlay = { tiles: PlacedTile[]; word: string; points: number };

export type Cursor = { row: number; col: number; direction: Direction };

function isSame(a: PlacedTile[], b: PlacedTile[]): boolean {
	const text = (tiles: PlacedTile[]) =>
		tiles
			.map(({ row, col, letter, joker }) => `${key(row, col)}${letter}${joker}`)
			.toSorted()
			.join();
	return text(a) === text(b);
}

/** One running game: the state from the server and the tiles the player is moving around. */
export class GameSession {
	game: Game = $state.raw(undefined!);
	tiles: RackTile[] = $state.raw([]);
	/** What was sent to the server, until it answers. */
	sending: Action['type'] | 'claim' | null = $state(null);
	/** The opponent's move that the player hasn't reacted to yet. */
	unread = $state(false);
	/** The opponent used a square where a letter was being tried out. */
	displaced = $state(false);
	/** The account was signed out, for example by a new password. */
	signedOut = $state(false);
	connected = $state(true);
	/** Key of the board square under the dragged tile. */
	hoveredSquare: number | null = $state(null);
	/** A tile laid before is in the hand now, so what was said about its word doesn't count. */
	lifted = $state(false);
	/** A tile dragged above the rack and the place where it would go. */
	sorting: { id: number; to: number } | null = $state.raw(null);
	/** Where the next typed or tapped letter goes. */
	cursor: Cursor | null = $state.raw(null);
	/** Id of the tile on the rack that waits for a tap on the board. */
	selected: number | null = $state(null);
	/** Why the last move was refused. */
	error: string | null = $state(null);

	readonly board = $derived(boardAfter(this.game.moves));
	readonly laid: PlacedTile[] = $derived(laidTiles(this.tiles));
	/** Words that the laid tiles make, null if they can't be laid like this. */
	readonly attempt = $derived(
		this.laid.length === this.tiles.filter((tile) => tile.square).length
			? tryOut(this.board, this.laid)
			: null
	);
	#saved: PlacedTile[][] = $state.raw([]);
	/** Plays put aside that are still possible, the best first. */
	readonly plays: SavedPlay[] = $derived(
		this.#saved
			.flatMap((tiles) => {
				const attempt = this.#hasLetters(tiles) ? tryOut(this.board, tiles) : null;
				return attempt && !this.game.result
					? [{ tiles, word: wordText(attempt.words[0]!), points: attempt.points }]
					: [];
			})
			.toSorted((a, b) => b.points - a.points)
	);
	/** The saved play that is laid now. */
	readonly laidPlay = $derived(this.plays.find(({ tiles }) => isSame(tiles, this.laid)) ?? null);
	/** Is the word in the dictionary? Only words that were already asked for. */
	readonly #known = new SvelteMap<string, boolean>();
	readonly wrongWords = $derived(
		(this.attempt?.words ?? []).filter((word) => this.#known.get(wordText(word)) === false)
	);
	/** All the words exist. */
	readonly confirmed = $derived(
		this.attempt?.words.every((word) => this.#known.get(wordText(word))) ?? false
	);
	/** Can the laid tiles be played, as far as it is known? */
	readonly playable = $derived(this.attempt !== null && this.wrongWords.length === 0);
	readonly canPlay = $derived(this.game.yourTurn && !this.sending);
	/** Words can be tried out also while the opponent is on turn. */
	readonly canLay = $derived(!this.game.result && !this.sending);
	/** Keys of the squares with the opponent's last word. */
	readonly highlighted: number[] = $derived.by(() => {
		const last = this.game.moves.at(-1);
		const tiles = last?.type === 'play' && !last.mine ? last.tiles : [];
		return tiles.map((tile) => key(tile.row, tile.col));
	});

	#onmove: (move: Move) => void;
	#socket: WebSocket | undefined;
	#watching = false;
	#timer: ReturnType<typeof setTimeout> | undefined;
	#attempts = 0;
	/** Runs out if the server doesn't answer. */
	#patience: ReturnType<typeof setTimeout> | undefined;
	/** Only the latest attempt to connect counts. */
	#latest = 0;

	/** `onmove` is called for every new move of the opponent. */
	constructor(game: Game, onmove: (move: Move) => void) {
		this.game = game;
		this.tiles = this.#restore() ?? [...game.rack].map(createTile);
		this.#saved = this.#restorePlays();
		this.unread = game.moves.at(-1)?.mine === false;
		this.#onmove = onmove;
	}

	get #storageKey() {
		return `${TILES}${this.game.id}`;
	}

	/** Remembers the order of the letters and what is laid, for when the app is opened again. */
	save() {
		try {
			if (this.game.result) return endSeen(this.game.id);
			const tiles = this.tiles.map(({ letter, chosen, square }) => ({ letter, chosen, square }));
			localStorage.setItem(this.#storageKey, JSON.stringify(tiles));
			const plays = this.plays.map(({ tiles }) => tiles);
			if (plays.length) localStorage.setItem(this.#storageKey + PLAYS, JSON.stringify(plays));
			else localStorage.removeItem(this.#storageKey + PLAYS);
		} catch {
			// the storage can be turned off or full, nothing important is there
		}
	}

	#restorePlays(): PlacedTile[][] {
		try {
			return JSON.parse(localStorage.getItem(this.#storageKey + PLAYS) ?? '[]');
		} catch {
			return [];
		}
	}

	#hasLetters(tiles: PlacedTile[]): boolean {
		const rack = [...this.game.rack];
		return tiles.every(({ letter, joker }) => {
			const index = rack.indexOf(joker ? '*' : letter);
			if (index !== -1) rack.splice(index, 1);
			return index !== -1;
		});
	}

	/** Puts the laid word aside and frees the letters for another one. */
	savePlay() {
		if (!this.confirmed) return;
		if (!this.laidPlay) this.#saved = [...this.#saved, this.laid];
		this.takeBackAll();
		this.cursor = this.selected = null;
	}

	forgetPlay(play: SavedPlay) {
		this.#saved = this.#saved.filter((tiles) => tiles !== play.tiles);
	}

	/** Lays the word instead of what is on the board now. */
	layPlay(tiles: PlacedTile[]) {
		this.takeBackAll();
		this.cursor = this.selected = null;
		for (const { letter, joker, row, col } of tiles) {
			const wanted = joker ? '*' : letter;
			const tile = this.tiles.find((tile) => tile.letter === wanted && !tile.square);
			if (tile) this.lay(tile.id, row, col, joker ? letter : null);
		}
	}

	/** Null if nothing was saved or the rack is different now. */
	#restore(): RackTile[] | null {
		try {
			const saved: Omit<RackTile, 'id'>[] = JSON.parse(
				localStorage.getItem(this.#storageKey) ?? '[]'
			);
			const letters = (text: Iterable<string>) => [...text].toSorted().join('');
			if (letters(saved.map((tile) => tile.letter)) !== letters(this.game.rack)) return null;
			return saved.map(({ letter, chosen, square }) => {
				const taken = square && this.board.has(key(square.row, square.col));
				if (taken && !this.game.result) this.displaced = true;
				const fits = square && !taken && !this.game.result && (letter !== '*' || chosen);
				return { ...createTile(letter), ...(fits && { chosen, square }) };
			});
		} catch {
			return null;
		}
	}

	/** Lays a good word on the board. Returns the move, null if there was an error. */
	async hint(): Promise<Candidate | null> {
		this.error = null;
		const moves = this.game.moves.length;
		try {
			const move = await api.hint(this.game.id);
			if (this.game.moves.length !== moves || !this.canPlay) return null;
			this.layPlay(move.type === 'play' ? move.tiles : []);
			return move;
		} catch (error) {
			this.error = errorText(error);
			return null;
		}
	}

	/** Listens to changes of the game. Returns a function that stops it. */
	connect(): () => void {
		this.#watching = true;
		void this.#open();
		let hiddenAt = 0;
		const onvisibilitychange = () => {
			this.#tellPresence();
			if (document.hidden) hiddenAt = Date.now();
			else if (Date.now() - hiddenAt > SHORT_BREAK) this.#renew();
			else this.#check();
		};
		const renew = () => this.#renew();
		const timer = setInterval(() => {
			if (!document.hidden) this.#check();
		}, CHECK);
		document.addEventListener('visibilitychange', onvisibilitychange);
		window.addEventListener('online', renew);
		return () => {
			clearInterval(timer);
			document.removeEventListener('visibilitychange', onvisibilitychange);
			window.removeEventListener('online', renew);
			this.#disconnect();
		};
	}

	/** The server sends notifications to those who don't look at the game. */
	#tellPresence() {
		if (this.#socket?.readyState === WebSocket.OPEN) {
			this.#socket.send(document.hidden ? 'away' : `seen ${this.game.moves.length}`);
		}
	}

	/** Asks for the current state. A connection that doesn't answer is replaced. */
	#check() {
		if (this.#socket?.readyState !== WebSocket.OPEN) return; // it is being opened already
		this.#socket.send('check');
		this.#expectAnswer();
	}

	#expectAnswer() {
		clearTimeout(this.#patience);
		this.#patience = setTimeout(() => this.#renew(), ANSWER);
	}

	/** Connects again without waiting for the old connection to fail. */
	#renew() {
		if (!this.#watching) return;
		clearTimeout(this.#timer);
		this.#attempts = 0;
		void this.#open();
	}

	#drop() {
		clearTimeout(this.#patience);
		if (!this.#socket) return;
		this.#socket.onopen = this.#socket.onmessage = this.#socket.onclose = null;
		this.#socket.close();
		this.#socket = undefined;
	}

	async #open() {
		const attempt = ++this.#latest;
		let socket: WebSocket;
		try {
			socket = await openSocket(`/games/${this.game.id}/live`);
		} catch (error) {
			if (attempt !== this.#latest) return;
			if (error instanceof ApiError && error.status === 401) this.signedOut = true;
			else this.#reconnect();
			return;
		}
		if (!this.#watching || attempt !== this.#latest) return socket.close();
		this.#drop();
		this.#socket = socket;
		this.#patience = setTimeout(() => {
			this.#drop();
			this.#reconnect();
		}, ANSWER);
		socket.onopen = () => this.#tellPresence();
		socket.onmessage = (event) => {
			this.connected = true;
			this.#attempts = 0;
			clearTimeout(this.#patience);
			this.#receive(JSON.parse(event.data));
			this.#tellPresence();
		};
		socket.onclose = () => {
			this.#drop();
			this.#reconnect();
		};
	}

	#reconnect() {
		if (!this.#watching) return;
		this.connected = false;
		const delay = Math.min(MAX_RECONNECT_DELAY, 250 * 2 ** this.#attempts++);
		this.#timer = setTimeout(() => void this.#open(), delay);
	}

	#disconnect() {
		this.#watching = false;
		clearTimeout(this.#timer);
		this.#drop();
	}

	#receive(game: Game) {
		const known = this.game.moves.length;
		if (game.moves.length < known) return; // the answers came out of order
		const news = game.moves.slice(known);
		// the answer to a move can get lost, but here the move is
		if (news.some((move) => move.mine)) this.sending = null;

		let tiles = this.tiles;
		if (news.some((move) => move.mine && move.type === 'play')) {
			tiles = tiles.filter((tile) => !tile.square);
		}
		this.game = game;
		if (news.length) this.#saved = this.plays.map(({ tiles }) => tiles);
		if (news.length) this.error = null;
		if (game.result) this.cursor = this.selected = null;
		if (news.length) this.unread = !news.at(-1)!.mine;
		// the opponent may have used a square where a tile was being tried out
		this.tiles = updateRack(tiles, game.rack).map((tile) => {
			const taken = tile.square && this.board.has(key(tile.square.row, tile.square.col));
			if (taken && !game.result) this.displaced = true;
			return tile.square && (game.result || taken) ? { ...tile, square: null, chosen: null } : tile;
		});
		if (this.cursor && !this.isFree(this.cursor.row, this.cursor.col)) this.cursor = null;
		news.filter((move) => !move.mine).forEach(this.#onmove);
	}

	/** Returns whether the server accepted the move. */
	send(action: Action): Promise<boolean> {
		return this.#request(action.type, () => api.move(this.game.id, action, this.game.moves.length));
	}

	/** Wins a game that the opponent left. */
	claim(): Promise<boolean> {
		return this.#request('claim', () => api.claim(this.game.id));
	}

	async #request(what: Action['type'] | 'claim', change: () => Promise<Game>): Promise<boolean> {
		const known = this.game.moves.length;
		this.sending = what;
		this.error = null;
		try {
			this.#receive(await change());
			return true;
		} catch (error) {
			if (this.game.moves.slice(known).some((move) => move.mine)) return true;
			this.error = errorText(error);
			// was it played or not?
			if (error instanceof ApiError && ['offline', 'already_moved'].includes(error.code)) {
				this.#renew();
			}
			playSound('wrong');
			return false;
		} finally {
			this.sending = null;
		}
	}

	/** Looks the laid words up in the dictionary, once the player stops for a moment. */
	checkWords(): (() => void) | undefined {
		const words = (this.attempt?.words ?? []).map(wordText);
		const unknown = words.filter((word) => !this.#known.has(word));
		if (!unknown.length) return;
		const timer = setTimeout(async () => {
			try {
				const wrong = await api.unknownWords(unknown);
				for (const word of unknown) this.#known.set(word, !wrong.includes(word));
			} catch {
				// the server checks the words again when they are played
			}
		}, 200);
		return () => clearTimeout(timer);
	}

	async play(): Promise<boolean> {
		const accepted = await this.send({ type: 'play', tiles: this.laid });
		if (accepted) this.cursor = null;
		return accepted;
	}

	isFree(row: number, col: number): boolean {
		return !this.laidAt(row, col) && !this.board.has(key(row, col));
	}

	/** The player's own tile on a square, not played yet. */
	laidAt(row: number, col: number): RackTile | undefined {
		return this.tiles.find((tile) => tile.square?.row === row && tile.square.col === col);
	}

	/** Lays a tile on the board. A tile laid there before gets the place where this one was. */
	lay(id: number, row: number, col: number, chosen: string | null = null) {
		const tile = this.tiles.find((tile) => tile.id === id);
		const other = this.laidAt(row, col);
		if (tile && other && other !== tile) {
			if (tile.square) this.#change(other.id, { square: tile.square });
			else {
				this.takeBack(other.id);
				const [from, to] = [tile, other].map(({ id }) => this.tiles.findIndex((t) => t.id === id));
				this.tiles = this.tiles.with(from!, this.tiles[to!]!).with(to!, this.tiles[from!]!);
			}
		}
		this.#change(id, { square: { row, col }, chosen: chosen ?? tile?.chosen ?? null });
		this.selected = null;
		if (this.cursor && !this.isFree(this.cursor.row, this.cursor.col)) this.#advance(1);
		playSound('tile');
	}

	chooseLetter(id: number, letter: string) {
		this.#change(id, { chosen: letter });
	}

	takeBack(id: number) {
		this.#change(id, { square: null, chosen: null });
	}

	takeBackAll() {
		this.error = null;
		this.unread = false;
		this.tiles = this.tiles.map((tile) => ({ ...tile, square: null, chosen: null }));
	}

	reorder(id: number, to: number) {
		this.tiles = reorder(this.tiles, id, to);
	}

	shuffle() {
		this.tiles = shuffle(this.tiles);
	}

	/**
	 * A free square was chosen: a selected tile goes there, otherwise typing starts there. Choosing
	 * the same square again turns the cursor down and then removes it.
	 */
	chooseSquare(row: number, col: number): number | null {
		if (!this.canLay || !this.isFree(row, col)) return null;
		const { selected, cursor } = this;
		if (selected !== null) {
			this.lay(selected, row, col);
			return selected;
		}
		if (cursor?.row === row && cursor.col === col) {
			if (cursor.direction === 'horizontal') this.turnCursor();
			else this.cursor = null;
		} else this.cursor = { row, col, direction: cursor?.direction ?? 'horizontal' };
		return null;
	}

	turnCursor() {
		if (!this.cursor) return;
		const direction = this.cursor.direction === 'horizontal' ? 'vertical' : 'horizontal';
		this.cursor = { ...this.cursor, direction };
	}

	/** Moves the cursor to the nearest free square; starts in the centre of the board. */
	moveCursor(direction: Direction, step: 1 | -1) {
		if (!this.canLay) return;
		if (this.cursor) {
			const previous = this.cursor;
			this.cursor = { ...previous, direction };
			if (!this.#advance(step)) this.cursor = { ...previous, direction };
			return;
		}
		this.cursor = { row: 7, col: 7, direction };
		if (!this.isFree(7, 7)) this.#advance(step);
	}

	/** Lays a tile with the letter at the cursor. `joker` forces the use of a joker. */
	type(letter: string, joker: boolean): boolean {
		if (!this.canLay || !this.cursor) return false;
		const tile = findTile(this.tiles, letter, joker);
		if (!tile) return false;
		this.lay(tile.id, this.cursor.row, this.cursor.col, tile.letter === '*' ? letter : null);
		return true;
	}

	/** Takes back the last tile before the cursor. */
	erase() {
		const last = this.cursor && this.#laidBefore(this.cursor);
		const tile = last ?? this.tiles.findLast((tile) => tile.square);
		if (!tile?.square) return;
		const direction = this.cursor?.direction ?? 'horizontal';
		this.cursor = { ...tile.square, direction };
		this.takeBack(tile.id);
	}

	#laidBefore({ row, col, direction }: Cursor): RackTile | undefined {
		for (;;) {
			if (direction === 'horizontal') col--;
			else row--;
			if (row < 0 || col < 0) return undefined;
			const tile = this.tiles.find((t) => t.square?.row === row && t.square.col === col);
			if (tile) return tile;
			if (!this.board.has(key(row, col))) return undefined;
		}
	}

	/** Moves the cursor over occupied squares. It disappears behind the edge of the board. */
	#advance(step: 1 | -1): boolean {
		if (!this.cursor) return false;
		let { row, col } = this.cursor;
		const { direction } = this.cursor;
		do {
			if (direction === 'horizontal') col += step;
			else row += step;
			if (Math.min(row, col) < 0 || Math.max(row, col) >= BOARD_SIZE) {
				this.cursor = null;
				return false;
			}
		} while (!this.isFree(row, col));
		this.cursor = { row, col, direction };
		return true;
	}

	#change(id: number, change: Partial<RackTile>) {
		this.error = null;
		this.unread = false;
		this.tiles = this.tiles.map((tile) => (tile.id === id ? { ...tile, ...change } : tile));
	}
}
