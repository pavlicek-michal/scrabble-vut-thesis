/** Chrome and others offer the installation by this event, other browsers have it in a menu. */
type InstallEvent = Event & { prompt: () => Promise<{ outcome: 'accepted' | 'dismissed' }> };

let offered: InstallEvent | null = $state.raw(null);

/** Installing the app on the phone. */
export const installation = {
	get possible(): boolean {
		return offered !== null;
	},
	async start() {
		const event = offered;
		offered = null; // it works only once
		await event?.prompt();
	},
	/** iPhones and iPads don't offer it, the player has to find it in the menu. */
	get byMenu(): boolean {
		const apple =
			/iPhone|iPad/.test(navigator.userAgent) ||
			(navigator.userAgent.includes('Macintosh') && navigator.maxTouchPoints > 1);
		return apple && !matchMedia('(display-mode: standalone)').matches;
	}
};

/** Has to run before the browser makes the offer. */
export function listenForInstallation() {
	const offer = (event: Event) => {
		event.preventDefault(); // the button is on the main page
		offered = event as InstallEvent;
	};
	const installed = () => (offered = null);
	addEventListener('beforeinstallprompt', offer);
	addEventListener('appinstalled', installed);
	return () => {
		removeEventListener('beforeinstallprompt', offer);
		removeEventListener('appinstalled', installed);
	};
}
