import { getDirectionCoordsAndSort, getTile } from '$lib/game/tilePlacement';

export function getWordFromTiles(tiles) {
	const { direction, sortedTiles } = getDirectionCoordsAndSort(tiles);
	if (!direction) return null;

	let start = sortedTiles[0].getPosition();
	let end = sortedTiles[sortedTiles.length - 1].getPosition();

	let word = '';
	if (direction === 'horizontal') {
		for (let i = start.col; i <= end.col; i++) {
			if (tiles.find((tile) => tile.getPosition().col === i)) {
				word += tiles.find((tile) => tile.getPosition().col === i).getLetter();
			} else {
				word += getTile(start.row, i);
			}
		}
	} else {
		for (let i = start.row; i <= end.row; i++) {
			if (tiles.find((tile) => tile.getPosition().row === i)) {
				word += tiles.find((tile) => tile.getPosition().row === i).getLetter();
			} else {
				word += getTile(i, start.col);
			}
		}
	}

	return word;
}
