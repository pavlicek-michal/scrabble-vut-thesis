export async function load({ fetch, url, request }) {
	const response = await fetch(import.meta.env.VITE_API_SERVER + '/get_user_games/', {
		method: 'GET',
		credentials: 'include'
	});

	if (!response.ok) {
		throw new Error('Failed to fetch games');
	}

	const data = await response.json();
	let games = data.games || [];

	return {
		games: games
	};
}
