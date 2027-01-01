<script lang="ts">
	// What happened after the player wanted notifications. Browsers often hide their question.
	import { notifications } from '#lib/notifications.svelte.ts';
	import { onDestroy } from 'svelte';

	const TEXTS = {
		asking:
			'Potvrď to ještě prohlížeči. Když se na nic neptá, klikni na zvoneček nahoře u adresy a povol upozornění.',
		dismissed:
			'Prohlížeč upozornění nepovolil. Klikni na ikonu nahoře vedle adresy a povol je tam.',
		denied:
			'Prohlížeč má upozornění zakázaná. Klikni na ikonu nahoře vedle adresy, povol je a načti stránku znovu.',
		failed: 'Upozornění se nepovedlo zapnout. Zkus to znovu, v anonymním okně nefungují.',
		done: 'Zapnuto, právě ti mělo jedno přijít. Když nepřišlo, povol prohlížeči upozornění v nastavení počítače nebo telefonu.'
	};

	onDestroy(() => notifications.forget());
</script>

<p role="status">{notifications.step ? TEXTS[notifications.step] : ''}</p>

<style>
	p {
		max-width: 34rem;
		color: var(--ink);
	}
	p:empty {
		display: none;
	}
</style>
