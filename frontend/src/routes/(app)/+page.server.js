// returns random 7 letters as array for Scrabble
export async function load({ fetch, url, request }) {
	let endpoint = import.meta.env.VITE_API_SERVER;

	// fetch the API for info about game
	const response = await fetch(`${endpoint}`, {
		method: 'GET',
		credentials: 'include',
		headers: {
			'Content-Type': 'application/json'
		}
	}).then((response) => {
		if (response.ok) {
			return response.json();
		} else {
			throw new Error('Network response was not ok');
		}
	});

	console.log(response);

	let game_id = response.game_id;
	if (game_id) {
		return {
			game_id
		};
	}

	return {};
}
