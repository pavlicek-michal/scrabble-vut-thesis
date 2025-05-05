/* 
	@file (app)/+layout.server.js
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Server-side layout for the app route in SvelteKit
	@details This script checks if the user is logged in by sending a request to the API server and returns the user data if available.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
 */

// sends cookie to 127.0.0.1:8000/me/
export async function load({ fetch, cookies }) {
	const cookieHeader = cookies.get('access_token');
	const apiServer = import.meta.env.VITE_API_SERVER;

	if (!cookieHeader) {
		return {
			user: null
		};
	}

	// Check if JWT token is valid by sending a request to the API server
	const response = await fetch(apiServer + '/me/', {
		method: 'GET',
		headers: {
			'Content-Type': 'application/x-www-form-urlencoded',
			...(cookieHeader && { Cookie: `access_token=${cookieHeader}` }) // Include the cookie if it exists
		}
	})
		.then((response) => {
			if (response.ok) {
				return response.json();
			} else {
				return {
					user: null
				};
			}
		})
		.catch((error) => {
			console.error('There has been a problem with your fetch operation:', error);
			return {
				user: null
			};
		});

	if (response) {
		return {
			user: response
		};
	}
}
