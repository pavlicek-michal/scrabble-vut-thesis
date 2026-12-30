// Short synthesized sounds, so that there is nothing to download.
import { settings } from './settings.svelte.ts';

let context: AudioContext | undefined;

function tone(
	frequency: number,
	start: number,
	length: number,
	type: OscillatorType,
	volume = 0.12
) {
	if (!context) return;
	const at = context.currentTime + start;
	const oscillator = new OscillatorNode(context, { type, frequency });
	const gain = new GainNode(context, { gain: 0 });
	gain.gain.setValueAtTime(volume, at);
	gain.gain.exponentialRampToValueAtTime(0.0001, at + length);
	oscillator.connect(gain).connect(context.destination);
	oscillator.start(at);
	oscillator.stop(at + length);
}

const SOUNDS = {
	/** a wooden tile on the board */
	tile: () => {
		tone(190 + Math.random() * 40, 0, 0.07, 'triangle', 0.35);
		tone(1100, 0, 0.02, 'square', 0.03);
	},
	turn: () => {
		tone(523, 0, 0.18, 'sine');
		tone(784, 0.11, 0.28, 'sine');
	},
	wrong: () => tone(140, 0, 0.22, 'sawtooth', 0.08),
	won: () => [523, 659, 784, 1047].forEach((f, i) => tone(f, i * 0.12, 0.35, 'sine')),
	lost: () => [392, 330, 262].forEach((f, i) => tone(f, i * 0.16, 0.35, 'sine'))
};

export function playSound(name: keyof typeof SOUNDS) {
	// browsers allow sounds only after the first click or key
	if (!settings.sounds || navigator.userActivation?.hasBeenActive === false) return;
	context ??= new AudioContext();
	if (context.state === 'suspended') void context.resume();
	SOUNDS[name]();
}
