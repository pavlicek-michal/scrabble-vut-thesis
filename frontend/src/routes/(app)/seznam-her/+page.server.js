/*  
	@file (app)/seznam-her/+page.server.js
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Server-side code responsible for fetching the list of games from the server

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
 */

export async function load({ fetch, url, request }) {
	// Fetch the list of games from the server
	const response = await fetch(import.meta.env.VITE_API_SERVER + '/get_user_games/', {
		method: 'GET',
		credentials: 'include'
	});

	if (!response.ok) {
		return {
			games: []
		};
	}

	const data = await response.json();
	let games = data.games || [];

	return {
		games: games
	};
}
