import { api } from './api.ts';

/** Remembers that the player turned notifications off here, the browser would still allow them. */
const OFF = 'notifications-off';

type Status =
	| 'unknown'
	/** An iPhone allows them only in the installed app. */
	| 'unsupported'
	| 'off'
	/** Forbidden in the browser, only its settings can change it. */
	| 'denied'
	| 'on';

/** How far the player got with turning them on. */
type Step = 'asking' | 'dismissed' | 'denied' | 'failed' | 'done';

let status: Status = $state('unknown');
let step: Step | null = $state(null);

/** The service worker may never get ready, for example in a private window. In milliseconds. */
const PATIENCE = 10_000;

const supported = () =>
	'serviceWorker' in navigator && 'PushManager' in window && 'Notification' in window;

const ready = () =>
	Promise.race([
		navigator.serviceWorker.ready,
		new Promise<never>((_, reject) => setTimeout(reject, PATIENCE, new Error('no worker')))
	]);

/** The system can hide notifications of the whole browser, only seeing one proves they work. */
async function showExample() {
	const registration = await ready();
	await registration.showNotification('Upozornění fungují', {
		body: 'Takhle ti dáme vědět, že jsi na tahu.',
		tag: 'example',
		icon: '/icon-192.png',
		data: '/'
	});
}

async function subscribe() {
	const { pushManager } = await ready();
	const { key } = await api.pushKey();
	const options = { userVisibleOnly: true, applicationServerKey: key };
	const subscription = await pushManager.subscribe(options).catch(async () => {
		// made for a different key of the server
		await (await pushManager.getSubscription())?.unsubscribe();
		return pushManager.subscribe(options);
	});
	await api.subscribe(subscription.toJSON());
	status = 'on';
}

/** Shows on the icon of the installed app how many people wait for the player. */
export async function refreshBadge() {
	if (!('setAppBadge' in navigator)) return;
	try {
		await navigator.setAppBadge((await api.waiting()).count);
	} catch {
		// it isn't allowed or the server is away
	}
}

/** Removes notifications about a game that the player is looking at. */
export async function closeNotifications(gameId: string) {
	if (!supported()) return;
	try {
		const registration = await navigator.serviceWorker.getRegistration();
		const shown = await registration?.getNotifications({ tag: gameId });
		shown?.forEach((notification) => notification.close());
	} catch {
		// they can stay
	}
}

/** Notifications about turns when the app isn't open. */
export const notifications = {
	get status(): Status {
		return status;
	},

	/** What to tell the player after `enable`, see NotificationHelp. */
	get step(): Step | null {
		return step;
	},

	/** The player has read it. An open question of the browser stays. */
	forget() {
		if (step !== 'asking') step = null;
	},

	/** Finds out the state and renews the subscription for the signed in user. */
	async refresh() {
		if (!supported()) status = 'unsupported';
		else if (Notification.permission === 'denied') status = 'denied';
		else if (Notification.permission === 'default' || localStorage.getItem(OFF)) status = 'off';
		else await subscribe().catch(() => (status = 'off'));
	},

	/**
	 * Has to be called by a click, otherwise browsers don't ask the player. It can take forever:
	 * some browsers show only a small bell next to the address.
	 */
	async enable() {
		if (!supported()) return;
		step = 'asking';
		try {
			const permission = await Notification.requestPermission();
			localStorage.removeItem(OFF);
			if (permission === 'granted') {
				await subscribe();
				step = 'done';
				await showExample().catch(() => {});
			} else {
				status = permission === 'denied' ? 'denied' : 'off';
				step = permission === 'denied' ? 'denied' : 'dismissed';
			}
		} catch {
			step = 'failed';
		}
	},

	async disable() {
		localStorage.setItem(OFF, '1');
		step = null;
		await this.leave();
	},

	/** The next user of this browser must not get them. */
	async leave() {
		if ('clearAppBadge' in navigator) await navigator.clearAppBadge().catch(() => {});
		if (supported()) {
			const registration = await navigator.serviceWorker.getRegistration();
			const subscription = await registration?.pushManager.getSubscription();
			if (subscription) {
				await api.unsubscribe(subscription.endpoint);
				await subscription.unsubscribe();
			}
		}
		if (status === 'on') status = 'off';
	}
};
