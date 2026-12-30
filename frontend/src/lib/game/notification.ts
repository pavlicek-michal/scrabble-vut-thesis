/** Tells the player that it is their turn if they are looking at something else. */
export function notifyTurn() {
	if (document.hidden && 'Notification' in window && Notification.permission === 'granted') {
		new Notification('Jsi na tahu!', {
			body: 'Protihráč právě hrál. Je čas na tvůj tah!',
			icon: '/favicon.png'
		});
	}
}

export function askForNotifications() {
	if ('Notification' in window && Notification.permission === 'default') {
		void Notification.requestPermission();
	}
}
