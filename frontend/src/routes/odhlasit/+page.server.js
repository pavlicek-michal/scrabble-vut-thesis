/*  
	@file odhlasit/+page.server.js
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Server-side script for logging out the user
	@details This script is responsible for logging out the user by deleting the access token cookie.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
 */

import { redirect } from '@sveltejs/kit';

// sends cookie to 127.0.0.1:8000/me/
export async function load({ fetch, cookies }) {
	cookies.delete('access_token', {
		path: '/',
		httpOnly: true,
		sameSite: 'None',
		secure: true,
		domain: 'skrebl.cz'
	});
}
