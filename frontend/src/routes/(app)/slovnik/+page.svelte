<script lang="ts">
	import { api, errorText } from '#lib/api.ts';
	import Icon from '#lib/components/Icon.svelte';

	/** Milliseconds without typing. */
	const PAUSE = 200;

	let typed = $state('');
	const word = $derived(typed.trim().toLocaleUpperCase('cs'));
	let answer = $state.raw<{ word: string; valid: boolean } | null>(null);
	let problem = $state('');

	$effect(() => {
		const asked = word;
		problem = '';
		if (asked.length < 2) {
			answer = null;
			return;
		}
		let current = true;
		const timer = setTimeout(async () => {
			try {
				const unknown = await api.unknownWords([asked]);
				if (current) answer = { word: asked, valid: unknown.length === 0 };
			} catch (error) {
				if (!current) return;
				answer = null;
				problem = errorText(error);
			}
		}, PAUSE);
		return () => {
			current = false;
			clearTimeout(timer);
		};
	});

	type Kind = { name: string; yes: string; examples: string; no?: string };
	// every example is checked by a test
	const KINDS: Kind[] = [
		{
			name: 'Podstatná jména',
			yes: 'Všechny pády, jednotné i množné číslo, také zdrobněliny.',
			examples: 'pes, psem, psů, pejskovi',
			no: 'Jména lidí a míst, zkratky: Petr, Praha, USA, DVD.'
		},
		{
			name: 'Přídavná jména',
			yes: 'Všechny rody a pády, stupňování, krátké i přivlastňovací tvary.',
			examples: 'hezkými, nejhezčí, nehezký, zdráv, otcův',
			no: 'Obecná čeština a tvary od jmen: hezkej, hezkýho, Petrův.'
		},
		{
			name: 'Zájmena',
			yes: 'Všechny tvary.',
			examples: 'mě, tomuto, kterými, jejichž, cokoli',
			no: 'Obecná čeština: kterej, mýho.'
		},
		{
			name: 'Číslovky',
			yes: 'Základní, řadové, druhové i násobné ve všech pádech.',
			examples: 'dvěma, třem, pátého, dvojí, třikrát',
			no: 'Obecná čeština: vosum, sedum.'
		},
		{
			name: 'Slovesa',
			yes: 'Všechny osoby a časy, rozkaz, podmiňovací způsob, přechodníky i zápor.',
			examples: 'dělám, nedělal, dělejte, udělán, dělajíc, dělati, bychom',
			no: 'Stažené a zastaralé tvary: dělals, dělalť.'
		},
		{
			name: 'Příslovce',
			yes: 'Také stupňovaná a záporná.',
			examples: 'rychleji, nejrychleji, líp, nehezky, doma',
			no: 'Obecná čeština: zejtra.'
		},
		{
			name: 'Předložky',
			yes: 'Všechny, které mají aspoň dvě písmena.',
			examples: 'ke, ze, pode, kvůli, skrz',
			no: 'Jednopísmenné: k, s, v, z. Nejkratší slovo má dvě písmena.'
		},
		{
			name: 'Spojky',
			yes: 'Všechny, které mají aspoň dvě písmena, i s osobou.',
			examples: 'že, ani, neboť, abychom, kdybyste'
		},
		{
			name: 'Částice',
			yes: 'Běžné částice.',
			examples: 'ať, kéž, asi, prý, copak'
		},
		{
			name: 'Citoslovce',
			yes: 'Jen ta, která jsou v soutěžním seznamu krátkých slov.',
			examples: 'hej, uf, hup, cvak',
			no: 'Většina ostatních: haf, mňau, ahoj, au.'
		}
	];
</script>

<svelte:head><title>Slovník – Slovosled</title></svelte:head>

<main>
	<h1>Slovník</h1>

	<section class="search">
		<div class="field">
			<label for="word">Platí tohle slovo?</label>
			<input
				id="word"
				type="search"
				bind:value={typed}
				maxlength="15"
				autocomplete="off"
				autocapitalize="none"
				spellcheck="false"
			/>
		</div>
		<p class={['answer', { valid: answer?.valid }]} role="status">
			{#if problem}
				{problem}
			{:else if answer}
				<Icon name={answer.valid ? 'check' : 'close'} />
				<b>{answer.word}</b>
				{answer.valid ? 'platí' : 've slovníku není'}
			{/if}
		</p>
	</section>

	<section>
		<h2>Co se dá zahrát</h2>
		<p>
			Skoro dva miliony tvarů o&nbsp;dvou až patnácti písmenech. Z&nbsp;hovorových slov jsou tu ta
			běžná, třeba polívka nebo kafe.
		</p>
		<div class="kinds">
			{#each KINDS as { name, yes, examples, no } (name)}
				<details name="kinds">
					<summary>{name}</summary>
					<div class="rule yes">
						<Icon name="check" />
						<p><span class="visually-hidden">Platí:</span> {yes} <i>{examples}</i></p>
					</div>
					{#if no}
						<div class="rule no">
							<Icon name="close" />
							<p><span class="visually-hidden">Neplatí:</span> {no}</p>
						</div>
					{/if}
				</details>
			{/each}
		</div>
	</section>

	<section>
		<h2>Odkud slova jsou</h2>
		<ul>
			<li>
				<a href="https://scrabble.hrejsi.cz/pravidla/blex.htm">Blex Klasik</a>: soutěžní seznam,
				hlavně slova o&nbsp;2 až 5 písmenech. Platí celý.
			</li>
			<li>
				<a href="https://ufal.mff.cuni.cz/morfflex">MorfFlex CZ 2.1</a>: z&nbsp;něj je většina
				tvarů, tedy skloňování a&nbsp;časování.
			</li>
			<li>
				<a href="https://www.pspad.com">Slovník editoru PSPad</a> od Jana Fialy: podle něj se pozná, která
				slova z&nbsp;MorfFlexu lidé opravdu používají.
			</li>
			<li>
				<a href="https://cs.wiktionary.org">Wikislovník</a>: potvrzuje pár delších slov, která
				v&nbsp;MorfFlexu chybí.
			</li>
		</ul>
	</section>

	<section>
		<h2>Autorská práva</h2>
		<p>
			MorfFlex CZ vytvořili Jan Hajič, Jaroslava Hlaváčová, Marie Mikulová, Milan Straka
			a&nbsp;Barbora Štěpánková na Univerzitě Karlově. Je pod licencí
			<a href="https://creativecommons.org/licenses/by-nc-sa/4.0/deed.cs">
				CC&nbsp;BY-NC-SA&nbsp;4.0
			</a>: dá se používat a&nbsp;upravovat, když se uvedou autoři, nic se na tom nevydělává
			a&nbsp;výsledek má stejnou licenci. Slovosled z&nbsp;něj používá upravený výběr a&nbsp;je
			zdarma.
		</p>
	</section>
</main>

<style>
	main {
		display: grid;
		gap: 1.2rem;
		max-width: 36rem;
		margin-inline: auto;
		padding: 28px 16px 56px;
	}
	section {
		display: grid;
		gap: 0.7rem;
		padding: 1.1rem 1rem;
		border-radius: 14px;
		background-color: var(--surface);
	}
	.search input {
		font: 700 1.3rem var(--display);
		text-transform: uppercase;
	}
	/* as high as the answer, so that nothing below moves */
	.answer {
		display: flex;
		align-items: center;
		gap: 0.4rem;
		min-height: 1.9rem;
		color: var(--error);
	}
	.answer.valid {
		color: var(--link);
	}
	.answer b {
		font: 700 1.2rem var(--display);
	}
	details {
		border-top: 1px solid var(--line);
	}
	details[open] {
		padding-bottom: 0.7rem;
	}
	summary {
		padding-block: 0.6rem;
	}
	.rule {
		display: flex;
		gap: 0.5rem;
		padding-block: 0.15rem;
	}
	.yes :global(svg) {
		color: var(--link);
	}
	.no :global(svg) {
		color: var(--error);
	}
	.rule i {
		display: block;
		font: 600 1.05rem var(--display);
	}
	ul {
		display: grid;
		gap: 0.5rem;
		margin: 0;
		padding-left: 1.2rem;
	}
</style>
