/*  
	@file src/lib/stores/toast.svelte.js
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Store for managing toast notifications in Svelte application.
	@details There is another component for displaying the toasts in the UI that uses this store.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
 */

import { readable, get } from 'svelte/store';

// Toast state using runes
export const toasts = $state([]);

// Unique ID for each toast
let id = 0;

// Function to show a toast
export function showToast(message, options = {}) {
	const newId = id++;
	const toast = {
		id: newId,
		message,
		type: options.type || 'info',
		duration: options.duration || 3000,
		timestamp: Date.now()
	};

	// Add toast to the array
	toasts.push(toast);

	// Remove toast after duration
	setTimeout(() => {
		removeToast(newId);
	}, toast.duration);

	return newId;
}

// Function to manually remove a toast
export function removeToast(id) {
	const index = toasts.findIndex((t) => t.id === id);
	if (index !== -1) {
		toasts.splice(index, 1);
	}
}

// Export toasts as a readable store
export const getToasts = () => {
	console.log(toasts);
	return readable(toasts);
};
