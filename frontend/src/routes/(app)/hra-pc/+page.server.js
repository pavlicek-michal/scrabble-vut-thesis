/*  
	@file (app)/hra-pc/+page.server.js
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Server-side code for the Scrabble game with AI opponent
	@details This file either starts a new game or loads an existing game based on the gameId URL parameter.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
 */

// returns random 7 letters as array for Scrabble
export async function load({ fetch, url, request }) {
	// try to get param gameId
	let gameId = url.searchParams.get('gameId');
	let gameDifficulty = url.searchParams.get('obtiznost');
	if (gameId) {
		// if gameId is present, return it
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
		const letterBag = body.letter_bag;
		const playerPoints = body.player_points;
		const opponentPoints = body.opponent_points;

		return {
			rack,
			gameId,
			moves,
			letterBag,
			playerPoints,
			opponentPoints,
			gameDifficulty
		};
	}

	let endpoint = import.meta.env.VITE_API_SERVER + '/start_pc_game/';

	// fetch the API for info about game
	const response = await fetch(`${endpoint}`, {
		method: 'POST',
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
	gameId = body.game_id;
	const rack = body.rack;
	const letterBag = body.letter_bag;
	const moves = [];
	const opponentPoints = 0;
	const playerPoints = 0;

	return {
		gameId,
		rack,
		letterBag,
		moves,
		opponentPoints,
		playerPoints,
		gameDifficulty
	};
}
