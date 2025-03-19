// returns random 7 letters as array for Scrabble
export async function load({ params, url }) {
	const letters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ';
	const randomLetters = Array.from({ length: 7 }, () =>
		letters.charAt(Math.floor(Math.random() * letters.length))
	);
	return {
		randomLetters
	};
}
