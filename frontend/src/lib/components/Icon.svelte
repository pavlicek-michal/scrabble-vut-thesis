<script lang="ts" module>
	const PATHS = {
		shuffle: 'M3 7h3l10 10h5M3 17h3l3-3M13 10l3-3h5M18 4l3 3-3 3M18 14l3 3-3 3',
		recall: 'M12 4v12M7 11l5 5 5-5M5 20h14',
		first: 'M18 5l-7 7 7 7M7 5v14',
		previous: 'M15 5l-7 7 7 7',
		next: 'M9 5l7 7-7 7',
		last: 'M6 5l7 7-7 7M17 5v14',
		eye: 'M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12zM12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z',
		'eye-off':
			'M3 3l18 18M10 5.2A10 10 0 0 1 12 5c6 0 10 7 10 7a18 18 0 0 1-3 3.6M6 7a17 17 0 0 0-4 5s4 7 10 7a10 10 0 0 0 4.5-1M9.9 9.9a3 3 0 0 0 4.2 4.2',
		sound: 'M4 9v6h4l5 4V5L8 9zM16.5 9a4 4 0 0 1 0 6M19 6.5a8 8 0 0 1 0 11',
		'sound-off': 'M4 9v6h4l5 4V5L8 9zM17 9.5l5 5M22 9.5l-5 5',
		keyboard: 'M3 6h18v12H3zM7 10h.01M11 10h.01M15 10h.01M18 10h.01M8 14h8',
		exchange: 'M4 8h15M15 4l4 4-4 4M20 16H5M9 12l-4 4 4 4',
		skip: 'M5 5l9 7-9 7zM19 5v14',
		user: 'M12 4a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM4 21c0-4.500 3.500-6 8-6s8 1.500 8 6',
		check: 'M5 13l5 5L20 7',
		whole: 'M9 3v6H3M15 3v6h6M9 21v-6H3M15 21v-6h6',
		share: 'M12 15V3M8 7l4-4 4 4M7 11H5v10h14V11h-2',
		copy: 'M9 9h11v11H9zM5 15H4V4h11v1'
	};
	export type IconName = keyof typeof PATHS;
</script>

<script lang="ts">
	let { name }: { name: IconName } = $props();
</script>

<svg viewBox="0 0 24 24" aria-hidden="true"><path d={PATHS[name]} /></svg>

<style>
	svg {
		width: 1.4em;
		height: 1.4em;
		flex: none;
		fill: none;
		stroke: currentColor;
		stroke-width: 2.2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
</style>
