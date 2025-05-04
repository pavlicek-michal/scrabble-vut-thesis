/*  
	@file src/lib/stores/userStore.svelte.js
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Store for managing user state in the game. Used for storing user data such as nickname, email, id, and avatar.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
 */

export const userStore = $state({
	nickname: '',
	email: '',
	id: '',
	avatar: ''
});
