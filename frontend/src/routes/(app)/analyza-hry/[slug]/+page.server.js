export async function load({ fetch, url, request, params }) {
	console.log(params.slug);
	const gameId = params.slug;

	if (!gameId) {
		return {
			randomLetters: [],
			moves: [],
			opponentNickname: 'Guest',
			letterBag: null,
			gameId: null
		};
	}

	let endpoint = import.meta.env.VITE_API_SERVER + '/get_game';

	try {
		const response = await fetch(`${endpoint}/${gameId}/`, {
			method: 'GET',
			credentials: 'include',
			headers: {
				'Content-Type': 'application/json'
			}
		});

		if (!response.ok) {
			// Handles any non-2xx status
			console.log('API unavailable or error:', response.status);
			return {
				rack: [],
				opponentRack: [],
				moves: [],
				opponentNickname: 'Guest',
				letterBag: null,
				gameId: gameId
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
	} catch (error) {
		// Handles network errors or other fetch failures
		console.log('Fetch error:', error.message);
		return {
			rack: [],
			opponentRack: [],
			moves: [],
			opponentNickname: 'Guest',
			letterBag: null,
			gameId: gameId
		};
	}
}
