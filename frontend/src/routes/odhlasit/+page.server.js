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
	userStore.nickname = null;
	userStore.email = null;
	userStore.id = null;
	userStore.avatar = null;
}
