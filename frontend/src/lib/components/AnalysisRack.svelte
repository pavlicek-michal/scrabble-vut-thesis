<script>
	import Tile from './Tile.svelte';

	let { rack, name } = $props();
</script>

<section>
	<div class="player-info">
		<div class="info">
			<h3>{name}</h3>
		</div>
		<div class="score">34</div>
	</div>
	<div class="rack">
		{#if rack}
			{#if typeof rack == 'string'}
				{#each rack as letter}
					<Tile {letter} onBoard={true} tile={{ getValue: () => 1 }} />
				{/each}
			{:else}
				{#each Object.entries(rack) as [letter, num]}
					{#if letter}
						{#each Array(num) as _}
							<Tile
								{letter}
								onBoard={true}
								tile={{
									getValue: () => {
										return 1;
									}
								}}
							/>
						{/each}
					{/if}
				{/each}
			{/if}
		{/if}
	</div>
</section>

<style>
	section {
		display: flex;
		width: 100%;
		justify-content: space-between;

		align-items: center;
		gap: 20px;
		margin-top: 20px;
		margin-bottom: 20px;
	}

	.player-info {
		display: flex;
		align-items: center;

		border: 4px solid var(--primary);
		background-color: var(--brownish);
		border-radius: var(--border-radius);

		padding: 10px;

		gap: 15px;

		height: 100%;

		width: max-content;
	}

	.info h3 {
		margin: 0;
		font-size: 24px;
		font-weight: 500;
	}
	.score {
		font-size: 34px;
		font-weight: bold;

		align-self: flex-start;

		line-height: 32px;
	}
	.rack {
		display: flex;
		gap: 10px;

		background-color: var(--brownish);

		padding: 7px 10px;
		border-radius: var(--border-radius);
	}
	.tile {
		min-width: var(--letter-size);
		min-height: var(--letter-size);
		background-color: #ccc;
		display: flex;
		justify-content: center;
		align-items: center;
		font-size: 2rem;
		border-radius: 5px;
	}
</style>
