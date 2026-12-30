// Preferences of this browser.

export type Theme = 'system' | 'light' | 'dark';

const KEY = 'settings'; // also read in app.html
const DEFAULTS = { theme: 'system' as Theme, sounds: true, letters: false };

function stored(): Partial<typeof DEFAULTS> {
	try {
		return JSON.parse(localStorage.getItem(KEY) ?? '{}');
	} catch {
		return {};
	}
}

export const settings = $state({ ...DEFAULTS, ...stored() });

export function changeSettings(change: Partial<typeof DEFAULTS>) {
	Object.assign(settings, change);
	if (settings.theme === 'system') delete document.documentElement.dataset.theme;
	else document.documentElement.dataset.theme = settings.theme;
	try {
		localStorage.setItem(KEY, JSON.stringify(settings));
	} catch {
		// the settings last only until the page is closed
	}
}
