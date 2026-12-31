/** Chrome and others offer the installation by this event, other browsers have it in a menu. */
type InstallEvent = Event & { prompt: () => Promise<{ outcome: 'accepted' | 'dismissed' }> };

/**
 * How the app can be installed: by a button, by hand in the menu of an iPhone or an Android phone,
 * or not at all in a browser inside another app, for example Messenger.
 */
export type Way = 'button' | 'apple' | 'android' | 'elsewhere';

let offered: InstallEvent | null = $state.raw(null);
let installed = $state(false);

/** Installing the app on the phone. */
export const installation = {
	/** Null if it is running as the app or if it is a computer without the offer. */
	get way(): Way | null {
		if (matchMedia('(display-mode: standalone)').matches) return null;
		if (offered) return 'button';
		const { userAgent, maxTouchPoints } = navigator;
		const apple =
			/iPhone|iPad/.test(userAgent) || (userAgent.includes('Macintosh') && maxTouchPoints > 1);
		if (!apple && !userAgent.includes('Android')) return null;
		if (/FBAN|FBAV|FB_IAB|Instagram/.test(userAgent)) return 'elsewhere';
		return apple ? 'apple' : 'android';
	},
	/** It has just been installed from this page. */
	get done(): boolean {
		return installed;
	},
	async start() {
		const event = offered;
		offered = null; // it works only once
		await event?.prompt();
	}
};

/** Has to run before the browser makes the offer. */
export function listenForInstallation() {
	const offer = (event: Event) => {
		event.preventDefault(); // we have our own button
		offered = event as InstallEvent;
	};
	const finish = () => {
		offered = null;
		installed = true;
	};
	addEventListener('beforeinstallprompt', offer);
	addEventListener('appinstalled', finish);
	return () => {
		removeEventListener('beforeinstallprompt', offer);
		removeEventListener('appinstalled', finish);
	};
}
