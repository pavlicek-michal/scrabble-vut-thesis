/*  
	@file (app)/hra/+page.server.js
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Server-side script for Scrabble game page
	@details This script gets the game ID from the URL and fetches the game data from the API.
			 It returns the game data to the client-side script for rendering.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
 */

// returns random 7 letters as array for Scrabble
export async function load({ fetch, url, request }) {
	const gameId = url.searchParams.get('gameId');
	if (!gameId) {
		// TODO: Handle this case
		return {
			randomLetters: null
		};
	}
	let endpoint = import.meta.env.VITE_API_SERVER + '/get_game';

	// fetch the API for info about game
	const response = await fetch(`${endpoint}/${gameId}/`, {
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
	const moves = body.moves;
	const opponentNickname = body.opponent_nickname;
	const letterBag = body.letter_bag;
	const playerPoints = body.player_points;
	const opponentPoints = body.opponent_points;

	return {
		rack,
		gameId,
		moves,
		opponentNickname,
		letterBag,
		playerPoints,
		opponentPoints
	};
}
