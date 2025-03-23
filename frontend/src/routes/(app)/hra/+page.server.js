// returns random 7 letters as array for Scrabble
export async function load({ fetch, url, request }) {
	const gameId = url.searchParams.get('gameId');
	if (!gameId) {
		// TODO: Handle this case
		return {
			randomLetters: null
		};
	}
	// fetch the API for info about game
	const response = await fetch(`http://localhost:8000/get_game/${gameId}/pavlyuchenko`);

	// get body
	console.log('Response:', response.status);
	if (response.status !== 200) {
		console.log('Error:', response.status);
		return {
			randomLetters: null
		};
	}
	const body = await response.json();
	console.log('Body:', body);

	const letters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ';
	const randomLetters = Array.from({ length: 7 }, () =>
		letters.charAt(Math.floor(Math.random() * letters.length))
	);

	return {
		randomLetters
	};
}
