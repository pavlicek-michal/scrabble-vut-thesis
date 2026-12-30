export type Toast = { id: number; message: string; type: 'info' | 'error' };

const DURATION = 5000;
let nextId = 0;

export const toasts: Toast[] = $state([]);

export function showToast(message: string, type: Toast['type'] = 'info') {
	const id = nextId++;
	toasts.push({ id, message, type });
	setTimeout(() => removeToast(id), DURATION);
}

export function removeToast(id: number) {
	const index = toasts.findIndex((toast) => toast.id === id);
	if (index !== -1) toasts.splice(index, 1);
}
