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
		return {
			user: response
		};
	}
}
