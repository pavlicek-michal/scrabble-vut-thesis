import { userStore } from '$lib/stores/userStore.svelte.js';
import { redirect } from '@sveltejs/kit';

// sends cookie to 127.0.0.1:8000/me/
export async function load({ fetch, cookies }) {
	if (userStore.nickname) return redirect(302, '/profil');

	const cookieHeader = cookies.get('access_token');

	const response = await fetch('http://localhost:8000/me/', {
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
				throw new Error('Network response was not ok');
			}
		})
		.catch((error) => {
			console.error('There has been a problem with your fetch operation:', error);
		});

	if (response) {
		return {
			user: response
		};
	}
}
