import { userStore } from '$lib/stores/userStore.svelte.js';
import { redirect } from '@sveltejs/kit';

// sends cookie to 127.0.0.1:8000/me/
export async function load({ fetch, cookies }) {
	console.log(userStore);
	cookies.delete('access_token', {
		path: '/'
	});
	userStore.nickname = null;
	userStore.email = null;
	userStore.id = null;
	userStore.avatar = null;
}
