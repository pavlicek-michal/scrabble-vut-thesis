/*
	@file (app)/+page.server.js
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Server-side script for the main page of the Skrebl.cz game.
	@details This script checks if user is in active game session and returns the game ID.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
*/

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
			return {};
		}
	});

	let game_id = response.game_id;
	if (game_id) {
		return {
			game_id
		};
	}

	return {};
}
