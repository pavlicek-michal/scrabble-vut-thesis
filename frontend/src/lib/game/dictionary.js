import { getDirectionCoordsAndSort } from '$lib/game/tilePlacement';

export function getWordFromTiles(tiles) {
	const { direction, sortedTiles } = getDirectionCoordsAndSort(tiles);
	if (!direction) return null;

	let word = '';
	for (let i = 0; i < sortedTiles.length; i++) {
		word += sortedTiles[i].letter;
	}

	return word;
}
