/** Pages that need an account send people to sign in or register and get them back by `zpet`. */
export function registration(path: string): string {
	return `/registrace?zpet=${encodeURIComponent(path)}`;
}

export function signIn(path: string): string {
	return `/prihlaseni?zpet=${encodeURIComponent(path)}`;
}

/** Where to go after signing in. Never to another site. */
export function returnPath(url: {
	searchParams: { get(name: string): string | null };
	origin: string;
}): string {
	try {
		const target = new URL(url.searchParams.get('zpet') ?? '/', url.origin);
		return target.origin === url.origin ? target.pathname + target.search : '/';
	} catch {
		return '/';
	}
}
