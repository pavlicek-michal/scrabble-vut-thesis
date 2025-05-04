/*  
	@file src/lib/stores/draggingStore.svelte.js
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Store for managing dragging state in the game.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
 */

export const draggingStore = $state({
	dragging: false,
	hoveredTile: null,
	rackHoveredTile: null,
	rackHoveredTileInstance: null
});
