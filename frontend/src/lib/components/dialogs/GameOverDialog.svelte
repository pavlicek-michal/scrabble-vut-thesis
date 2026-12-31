<script lang="ts">
	import { goto } from '$app/navigation';
	import { plainWord, points } from '#lib/text.ts';
	import type { Game, GameResult } from '#lib/types.ts';
	import Scoreboard from '../Scoreboard.svelte';
	import Dialog from './Dialog.svelte';

	type Props = { game: Game; result: GameResult; onrematch: () => void; onclose: () => void };
	let { game, result, onrematch, onclose }: Props = $props();

	const TITLES = { won: 'Výhra!', lost: 'Prohra', draw: 'Remíza' };
	const reason = $derived.by(() => {
		if (result.reason === 'scoreless') return 'Čtyři tahy po sobě nikdo nic nezahrál.';
		if (result.reason === 'resigned') {
			return result.outcome === 'won' ? 'Soupeř se vzdal.' : 'Hra skončila vzdáním.';
		}
		if (result.reason === 'abandoned') {
			return result.outcome === 'won'
				? 'Soupeř přestal hrát.'
				: 'Hra skončila, protože dlouho nepřišel tah.';
		}
		return 'Písmena došla, zbylá se odečetla.';
	});
	/** The player's word with the most points. */
	const best = $derived(
		game.moves
			.flatMap((move) => (move.type === 'play' && move.mine ? [move] : []))
			.toSorted((a, b) => b.points - a.points)[0]
	);
</script>

<Dialog title={TITLES[result.outcome]} {onclose}>
	<p>{reason}</p>
	<Scoreboard
		me={{ ...game.me, active: result.outcome === 'won' }}
		opponent={{ ...game.opponent, active: result.outcome === 'lost' }}
	/>
	{#if best}
		<p>Tvoje nejlepší slovo: <b>{plainWord(best.word)}</b> za {points(best.points)}.</p>
	{/if}
	<div class="buttons">
		<button class="button primary" onclick={onrematch}>
			{game.difficulty === null && !game.untimed ? 'Najít dalšího soupeře' : 'Hrát znovu'}
		</button>
		<button class="button" onclick={() => goto(`/analyza-hry/${game.id}`)}>Rozebrat hru</button>
		<button class="button" onclick={onclose}>Prohlédnout desku</button>
	</div>
</Dialog>
