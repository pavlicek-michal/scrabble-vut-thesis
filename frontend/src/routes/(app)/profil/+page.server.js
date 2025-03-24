import { userStore } from '$lib/stores/userStore.svelte.js';
import { redirect } from '@sveltejs/kit';

// sends cookie to 127.0.0.1:8000/me/
export async function load({ fetch, cookies }) {
	if (!userStore.nickname) return redirect(302, '/prihlaseni');
}
