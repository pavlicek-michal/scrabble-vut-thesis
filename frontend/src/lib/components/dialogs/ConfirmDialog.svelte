<script lang="ts">
	import Dialog from './Dialog.svelte';

	type Props = {
		title: string;
		text: string;
		confirm: string;
		cancel: string;
		danger?: boolean;
		onconfirm: () => void;
		onclose: () => void;
	};
	let { title, text, confirm, cancel, danger = false, onconfirm, onclose }: Props = $props();
</script>

<Dialog {title} {onclose}>
	<p>{text}</p>
	<div class="buttons">
		<button
			class={['button', danger ? 'danger' : 'primary']}
			onclick={() => {
				onclose();
				onconfirm();
			}}
		>
			{confirm}
		</button>
		<button class="button" onclick={onclose}>{cancel}</button>
	</div>
</Dialog>
