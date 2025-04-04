// returns random 7 letters as array for Scrabble
export async function load({ fetch, url, request, params }) {
	console.log(params.slug);
	const gameId = params.slug;
	if (!gameId) {
		// TODO: Handle this case
		return {
			randomLetters: null
		};
	}
	let endpoint = import.meta.env.VITE_API_SERVER + '/get_game';

	// fetch the API for info about game
	const response = await fetch(`${endpoint}/${gameId}`, {
		method: 'GET',
		credentials: 'include',
		headers: {
			'Content-Type': 'application/json'
		}
	});

	if (response.status !== 200) {
		console.log('Error:', response.status);
		return {
			rack: null
		};
	}
	const body = await response.json();
	const rack = body.rack;
	const opponentRack = body.opponent_rack;
	const moves = body.moves;
	const opponentNickname = body.opponent_nickname;
	const letterBag = body.letter_bag;

	console.log(rack, moves, opponentNickname, letterBag);

	return {
		rack: rack,
		opponentRack: opponentRack,
		moves: moves,
		opponentNickname: opponentNickname,
		letterBag: letterBag,
		gameId: gameId
	};
}
