<script lang="ts">
	// How to install the app on this phone. An iPhone doesn't let a page do it by one click.
	import { installation } from '#lib/install.svelte.ts';
	import Icon from './Icon.svelte';
</script>

{#if installation.done}
	<p>Hotovo. Otevři <b>Slovosled</b> z plochy telefonu a pokračuj tam.</p>
{:else if installation.way === 'button'}
	<button class="button primary" onclick={() => installation.start()}>Nainstalovat aplikaci</button>
{:else if installation.way === 'apple'}
	<ol>
		<li>
			Ťukni na <b>Sdílet</b> <span class="icon"><Icon name="share" /></span>. Když ho nevidíš, je
			pod tlačítkem <b>•••</b>.
		</li>
		<li>Vyber <b>Přidat na plochu</b> (někdy až pod <b>Více</b>).</li>
		<li>Otevři <b>Slovosled</b> z plochy a pokračuj tam.</li>
	</ol>
{:else if installation.way === 'android'}
	<ol>
		<li>Otevři nabídku prohlížeče <b>⋮</b>.</li>
		<li>Vyber <b>Přidat na plochu</b> nebo <b>Nainstalovat aplikaci</b>.</li>
		<li>Otevři <b>Slovosled</b> z plochy a pokračuj tam.</li>
	</ol>
{:else if installation.way === 'elsewhere'}
	<p>
		Tady aplikaci nainstalovat nejde. Otevři nabídku <b>•••</b> a vyber
		<b>Otevřít v prohlížeči</b>.
	</p>
{/if}

<style>
	ol {
		display: grid;
		gap: 0.6rem;
		max-width: 26rem;
		margin: 0;
		padding-left: 1.4em;
		text-align: left;
	}
	li::marker {
		color: var(--link);
		font-weight: 700;
	}
	.icon {
		color: var(--link);
		vertical-align: -0.25em;
	}
	.icon :global(svg) {
		display: inline;
	}
</style>
