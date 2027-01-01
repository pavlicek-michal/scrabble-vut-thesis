/** The invitation from which the app was installed. It is opened until it leads to a game. */
const KEY = 'invitation-done';

/** The page of the invitation to a game or to a league. */
export function installedFrom(url: URL): string | null {
	for (const page of ['pozvanka', 'liga']) {
		const code = url.searchParams.get(page);
		if (code && localStorage.getItem(KEY) !== code) return `/${page}/${encodeURIComponent(code)}`;
	}
	return null;
}

export function finishInvitation(code: string) {
	localStorage.setItem(KEY, code);
}
