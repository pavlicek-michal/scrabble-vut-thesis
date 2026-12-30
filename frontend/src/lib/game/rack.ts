import type { PlacedTile } from '../types.ts';

/** A tile owned by the player, either on the rack or laid on the board but not played yet. */
export type RackTile = {
	id: number;
	/** '*' is a joker. */
	letter: string;
	/** The letter chosen for a joker on the board. */
	chosen: string | null;
	square: { row: number; col: number } | null;
};

let nextId = 0;

export function createTile(letter: string): RackTile {
	return { id: nextId++, letter, chosen: null, square: null };
}

/**
 * Updates the tiles to match the letters from the server. Tiles that the player still has keep
 * their order and place on the board.
 */
export function updateRack(tiles: RackTile[], letters: string): RackTile[] {
	const missing = [...letters];
	const kept = tiles.filter((tile) => {
		const index = missing.indexOf(tile.letter);
		if (index !== -1) missing.splice(index, 1);
		return index !== -1;
	});
	return [...kept, ...missing.map(createTile)];
}

/** Tiles laid on the board. A joker without a letter doesn't count yet. */
export function laidTiles(tiles: RackTile[]): PlacedTile[] {
	return tiles.flatMap(({ letter, chosen, square }) => {
		const joker = letter === '*';
		const shown = joker ? chosen : letter;
		return square && shown ? [{ ...square, letter: shown, joker }] : [];
	});
}

const withoutAccent = (letter: string) => letter.normalize('NFD').charAt(0);

/**
 * The tile on the rack to use for a typed letter: the letter itself, then the same letter with an
 * accent (for keyboards without Czech letters), then a joker.
 */
export function findTile(tiles: RackTile[], letter: string, joker: boolean): RackTile | undefined {
	const rack = tiles.filter((tile) => !tile.square);
	const jokerTile = rack.find((tile) => tile.letter === '*');
	if (joker) return jokerTile;
	return (
		rack.find((tile) => tile.letter === letter) ??
		rack.find((tile) => withoutAccent(tile.letter) === letter) ??
		jokerTile
	);
}

/** Moves a tile to the place of another one. */
export function reorder(tiles: RackTile[], id: number, targetId: number): RackTile[] {
	const from = tiles.findIndex((tile) => tile.id === id);
	const to = tiles.findIndex((tile) => tile.id === targetId);
	const tile = tiles[from];
	if (!tile || to === -1) return tiles;
	const result = tiles.toSpliced(from, 1);
	result.splice(to, 0, tile);
	return result;
}

export function shuffle(tiles: RackTile[]): RackTile[] {
	const result = [...tiles];
	for (let i = result.length - 1; i > 0; i--) {
		const j = Math.floor(Math.random() * (i + 1));
		[result[i], result[j]] = [result[j]!, result[i]!];
	}
	return result;
}
