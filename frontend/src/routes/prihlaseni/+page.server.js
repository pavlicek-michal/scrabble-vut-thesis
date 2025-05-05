/*  
	@file prihlaseni/+page.server.js
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Server side script for the login page of the Skrebl.cz web application.
	@details This script handles the server-side logic for the login page,
			 including fetching user data from the API and redirecting to
			 the home page if the user is already logged in.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
 */
import { userStore } from '$lib/stores/userStore.svelte.js';
import { redirect } from '@sveltejs/kit';

// sends cookie to 127.0.0.1:8000/me/
export async function load({ fetch, cookies }) {
	const cookieHeader = cookies.get('access_token');

	const response = await fetch(import.meta.env.VITE_API_SERVER + '/me/', {
		method: 'GET',
		headers: {
			'Content-Type': 'application/x-www-form-urlencoded',
			...(cookieHeader && { Cookie: `access_token=${cookieHeader}` }) // Include the cookie if it exists
		}
	})
		.then((response) => {
			if (response.ok) {
				return response.json();
			}
		})
		.catch((error) => {
			console.error('There has been a problem with your fetch operation:', error);
		});

	if (response) {
		// means we got success response from the server,
		// the frontend page will be redirected to the home page
		return {
			user: response
		};
	}
}
