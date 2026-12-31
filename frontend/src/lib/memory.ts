import type { Game, User } from './types.ts';

/** What the app shows when it starts without the server. Belongs to the signed in user. */
type Memory = { user: User; running: Game[] };

const NAME = 'last-seen';

export function recall(): Memory | null {
	try {
		return JSON.parse(localStorage.getItem(NAME) ?? 'null');
	} catch {
		return null;
	}
}

export function remember(memory: Memory) {
	try {
		localStorage.setItem(NAME, JSON.stringify(memory));
	} catch {
		// without it the app only starts empty
	}
}

export function forget() {
	try {
		localStorage.removeItem(NAME);
	} catch {
		// nothing could be saved either
	}
}
