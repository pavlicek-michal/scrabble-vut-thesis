<script lang="ts">
	// A link to send to somebody
	import { showToast } from '#lib/toasts.svelte.ts';
	import Icon from './Icon.svelte';

	type Props = {
		link: string;
		/** What is written in the message with the link. */
		text: string;
		label: string;
	};
	let { link, text, label }: Props = $props();

	let copied = $state(false);

	async function copy() {
		try {
			await navigator.clipboard.writeText(link);
		} catch {
			return showToast('Odkaz se nepovedlo zkopírovat. Podrž na něm prst a zkopíruj ho.', 'error');
		}
		copied = true;
		setTimeout(() => (copied = false), 2000);
	}

	/** Phones offer the apps for messages. */
	const canShare = 'share' in navigator && matchMedia('(pointer: coarse)').matches;
	async function share() {
		try {
			await navigator.share({ text, url: link });
		} catch (error) {
			// closing the offer is fine
			if ((error as Error).name !== 'AbortError') await copy();
		}
	}
</script>

{#if canShare}
	<button class="button primary" onclick={share}>Poslat odkaz</button>
{/if}
<div class="link">
	<input readonly value={link} aria-label={label} onfocus={(e) => e.currentTarget.select()} />
	<button class={['button', { primary: !canShare }]} onclick={copy}>
		<Icon name={copied ? 'check' : 'copy'} />{copied ? 'Zkopírováno' : 'Zkopírovat'}
	</button>
</div>

<style>
	.link {
		display: flex;
		gap: 8px;
		width: min(100%, 34rem);
	}
	input {
		flex: 1;
		min-width: 0;
		height: 48px;
		padding-inline: 0.8em;
		border: 0;
		border-radius: var(--radius);
		background-color: var(--surface);
	}
</style>
