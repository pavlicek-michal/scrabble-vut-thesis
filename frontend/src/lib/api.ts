import { server } from './connection.svelte.ts';
import type {
	Action,
	Candidate,
	Difficulty,
	Game,
	Invitation,
	League,
	MailSettings,
	SavedAnalysis,
	User
} from './types.ts';

type Fetch = typeof fetch;

/** The server refused the request. `code` says why. */
export class ApiError extends Error {
	constructor(
		readonly status: number,
		readonly code: string,
		readonly words: string[] = []
	) {
		super(code);
	}

	/** Explanation for the player. */
	get text(): string {
		if (this.code === 'invalid_words') {
			const words = this.words.join(', ');
			return this.words.length === 1
				? `Slovo ${words} není ve slovníku.`
				: `Tahle slova nejsou ve slovníku: ${words}.`;
		}
		return MESSAGES[this.code] ?? 'Něco se nepovedlo. Zkus to prosím za chvíli.';
	}
}

const MESSAGES: Record<string, string> = {
	offline: 'Nelze se připojit k serveru. Zkus to prosím za chvíli.',
	wrong_credentials: 'Nesprávný e-mail nebo heslo.',
	email_taken: 'Tenhle e-mail už účet má. Přihlas se.',
	nickname_taken: 'Tahle přezdívka je zabraná. Zkus jinou.',
	bad_email: 'E-mail nemá správný tvar.',
	bad_nickname: 'Přezdívka musí mít 3 až 20 znaků.',
	bad_password: 'Heslo musí mít aspoň 6 znaků.',
	old_link: 'Tenhle odkaz už neplatí. Nech si poslat nový.',
	no_account: 'Ke hraní potřebuješ účet.',
	bad_subscription: 'Tenhle prohlížeč upozornění neumí.',
	signed_out: 'Přihlášení vypršelo. Přihlas se prosím znovu.',
	not_found: 'Tahle hra neexistuje.',
	game_over: 'Hra už skončila.',
	game_running: 'Analyzovat jde jen dohraná hra.',
	not_your_turn: 'Nejsi na tahu.',
	not_on_rack: 'Tato písmena nemáš na zásobníku.',
	bad_placement: 'Písmena musí ležet v jedné řadě bez mezer.',
	not_connected: 'Slovo musí navazovat na ostatní (první jde přes střed desky).',
	no_hints: 'Nápověda je jen ve hře proti počítači.',
	own_invitation: 'Tohle je tvoje pozvánka. Pošli ji někomu jinému.',
	invitation_used: 'Tuhle pozvánku už někdo přijal.',
	already_moved: 'Hra se mezitím posunula. Podívej se na desku.',
	too_early: 'Soupeř má ještě čas na tah.',
	too_many_requests: 'Příliš mnoho pokusů. Zkus to znovu za chvíli.',
	bad_league_name: 'Název ligy musí mít 1 až 30 znaků.',
	too_many_leagues: 'Víc než 10 lig najednou hrát nejde.',
	league_full: 'Liga je plná, vejde se do ní 10 hráčů.',
	not_enough_in_bag: 'Ve vaku už není dost písmen na výměnu.'
};

export function errorText(error: unknown): string {
	return error instanceof ApiError ? error.text : 'Něco se nepovedlo. Zkus to prosím za chvíli.';
}

/** A phone that has just woken up can wait for an answer that never comes. In milliseconds. */
const TIMEOUT = 15_000;

async function request<T>(
	path: string,
	init: RequestInit = {},
	fetcher: Fetch = fetch
): Promise<T> {
	let response: Response;
	let text: string;
	try {
		// those who can cancel the request know how long it takes
		const signal = init.signal ?? AbortSignal.timeout(TIMEOUT);
		response = await fetcher(`/api${path}`, { ...init, signal });
		text = await response.text();
	} catch (error) {
		if (init.signal?.aborted) throw error;
		server.reachable = false;
		throw new ApiError(0, 'offline');
	}
	const body = parse(text);
	// a proxy or a static hosting answered instead of the backend, which always sends JSON
	server.reachable = response.ok ? !text || body !== undefined : Boolean(body?.error);
	if (!server.reachable) throw new ApiError(0, 'offline');
	if (!response.ok) throw new ApiError(response.status, body.error, body.words);
	return body as T;
}

function parse(text: string) {
	try {
		return JSON.parse(text);
	} catch {
		return undefined;
	}
}

function post<T>(path: string, body: unknown, signal?: AbortSignal, method = 'POST'): Promise<T> {
	return request(path, {
		method,
		headers: { 'Content-Type': 'application/json' },
		body: JSON.stringify(body),
		signal
	});
}

export const api = {
	/** The signed in user or null. */
	async me(fetcher: Fetch): Promise<User | null> {
		try {
			return await request<User>('/me', {}, fetcher);
		} catch (error) {
			if (error instanceof ApiError && error.status === 401) return null;
			throw error;
		}
	},
	register: (nickname: string, email: string, password: string) =>
		post<User>('/register', { nickname, email, password }),
	login: (email: string, password: string) => post<User>('/login', { email, password }),
	rename: (nickname: string) => post<User>('/me', { nickname }, undefined, 'PATCH'),
	changePassword: (current: string, next: string) =>
		post<void>('/me/password', { current, new: next }),
	/** Can the server send a link for a new password? */
	canRecover: () => request<{ available: boolean }>('/password'),
	forgotPassword: (email: string) => post<void>('/password/forgot', { email }),
	/** Signs in too. */
	resetPassword: (token: string, next: string) =>
		post<User>('/password/reset', { token, new: next }),
	logout: () => post<void>('/logout', {}),

	/** The public key of the server for notifications. */
	pushKey: () => request<{ key: string }>('/push'),
	subscribe: (subscription: PushSubscriptionJSON) => post<void>('/push', subscription),
	unsubscribe: (endpoint: string) => post<void>('/push/stop', { endpoint }),
	mail: (fetcher: Fetch) => request<MailSettings>('/me/mail', {}, fetcher),
	setMail: (enabled: boolean) => post<void>('/me/mail', { enabled }),
	/** Turns e-mails off by the code from one of them. */
	stopMail: (token: string) => post<void>('/mail/stop', { token }),

	games: (fetcher: Fetch) => request<Game[]>('/games', {}, fetcher),
	game: (id: string, fetcher: Fetch) => request<Game>(`/games/${id}`, {}, fetcher),
	/** The number of games where other people wait for the user. */
	waiting: () => request<{ count: number }>('/waiting'),
	startComputerGame: (difficulty: Difficulty) => post<Game>('/games', { difficulty }),
	/** `after` is the number of moves so far, so that a move sent twice is played once. */
	move: (id: string, action: Action, after: number) =>
		post<Game>(`/games/${id}/moves`, action.type === 'resign' ? action : { ...action, after }),
	/** Which of the words aren't in the dictionary. */
	unknownWords: (words: string[]) => post<string[]>('/words', { words }),
	/** A good move for the player, only against the computer. */
	hint: (id: string) => request<Candidate>(`/games/${id}/hint`),
	/** Wins a game that the opponent left. */
	claim: (id: string) => post<Game>(`/games/${id}/claim`, {}),
	/** The code of an invitation to a game without a time limit. */
	invite: () => post<{ code: string }>('/invitations', {}),
	invitation: (code: string, fetcher: Fetch) =>
		request<Invitation>(`/invitations/${encodeURIComponent(code)}`, {}, fetcher),
	acceptInvitation: (code: string) =>
		post<{ gameId: string }>(`/invitations/${encodeURIComponent(code)}`, {}),
	/** Another game of the same friends. */
	rematch: (id: string) => post<{ gameId: string }>(`/games/${id}/rematch`, {}),
	leagues: (fetcher: Fetch) => request<League[]>('/leagues', {}, fetcher),
	league: (id: string, fetcher: Fetch) =>
		request<League>(`/leagues/${encodeURIComponent(id)}`, {}, fetcher),
	createLeague: (name: string) => post<League>('/leagues', { name }),
	joinLeague: (id: string) => post<League>(`/leagues/${encodeURIComponent(id)}/join`, {}),
	leaveLeague: (id: string) => post<void>(`/leagues/${encodeURIComponent(id)}/leave`, {}),
	/** What is already known about a finished game. */
	savedAnalyses: (id: string, fetcher: Fetch) =>
		request<SavedAnalysis[]>(`/games/${id}/analysis`, {}, fetcher),
	analyse: (id: string, moves: number, deep: boolean, signal: AbortSignal) =>
		post<Candidate[]>(`/games/${id}/analysis`, { moves, deep }, signal)
};

/** The server may want live connections at another address, where the cookie isn't sent. */
export async function openSocket(path: string): Promise<WebSocket> {
	const { ticket, address } = await post<{ ticket: string; address: string | null }>('/ticket', {});
	const url = new URL(`/api${path}`, address ?? location.origin);
	url.protocol = url.protocol.replace('http', 'ws');
	url.searchParams.set('ticket', ticket);
	return new WebSocket(url);
}
