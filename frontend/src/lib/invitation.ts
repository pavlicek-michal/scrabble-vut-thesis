/** The invitation from which the app was installed. It is opened until it leads to a game. */
const KEY = 'invitation-done';

export function installedFrom(url: URL): string | null {
	const code = url.searchParams.get('pozvanka');
	return code && localStorage.getItem(KEY) !== code ? code : null;
}

export function finishInvitation(code: string) {
	localStorage.setItem(KEY, code);
}
