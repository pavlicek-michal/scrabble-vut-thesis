<script>
	import GameBoard from '$lib/components/GameBoard.svelte';
	import Rack from '$lib/components/Rack.svelte';
	import { isPlacementValid } from '$lib/game/tilePlacement';

	import { tilesStore } from '$lib/stores/tilesStore.svelte';

	const VERTICAL = true;
	const HORIZONTAL = false;
</script>

<main>
	<div id="test">
		<section id="gameboard-rack">
			<GameBoard />
			<Rack />
		</section>
		<section id="game-info">
			<div id="players">
				<div id="player-one" class="player-card playing">
					<div class="player-info">
						<img
							src="https://encrypted-tbn0.gstatic.com/images?q=tbn:ANd9GcTwRRB5u3e9LzR-KmjuB5X10qfRUbtxupAUxQ&s"
							alt=""
							width="40"
						/>
						<div>
							<span class="player-name">Hráč 1</span>
							<span class="player-elo">Elo: 1313</span>
						</div>
					</div>
					<hr />
					<div class="player-game-info">
						<div class="score-current">
							<span class="score" id="score-player-one">0</span>
							<span id="score-added-one"></span>
						</div>
						<span class="time" id="time-player-one">15:23</span>
					</div>
				</div>
				<div id="player-two" class="player-card">
					<div class="player-info">
						<img
							src="https://encrypted-tbn0.gstatic.com/images?q=tbn:ANd9GcTwRRB5u3e9LzR-KmjuB5X10qfRUbtxupAUxQ&s"
							alt=""
							width="40"
						/>
						<div>
							<span class="player-name">Hráč 2</span>
							<span class="player-elo">Elo: 1321</span>
						</div>
					</div>
					<hr />
					<div class="player-game-info">
						<div class="score-current">
							<span class="score" id="score-player-two">0</span>
							<span id="score-added-two"></span>
						</div>
						<span class="time" id="time-player-two">42:38</span>
					</div>
				</div>
			</div>
			<div id="tile-bag">
				<img
					src="https://cdn-icons-png.flaticon.com/512/2662/2662503.png"
					alt=""
					class="icon"
					width="24"
				/>
				<p id="tile-bag-name">
					Vak s písmeny (<span id="pack-letters-left"></span>)
				</p>
				<hr />
				<span id="not-used">
					Zbývající písmena (<span id="samohlasky-left"></span>
					samohlásky,
					<span id="souhlasky-left"></span> souhlásek):
				</span>
				<br />
				<p id="letters-in-pack"></p>
			</div>
			<div id="history">
				<img
					src="https://cdn-icons-png.flaticon.com/512/3503/3503786.png"
					alt=""
					class="icon"
					width="24"
				/>
				<p id="history-heading">Historie tahů</p>
				<hr />
			</div>
			<div id="kriskros-info">Kris Kros • Varianta PLUS • 20 minut</div>
		</section>
	</div>
</main>

<style>
	:global(body) {
		overflow-y: hidden;
	}

	main {
		background-color: var(--bg-color);
		padding-top: 5px;
		height: 100%;
		width: 100%;

		display: flex;
		align-items: center;
		justify-content: center;
	}

	#test {
		display: grid;
		grid-template-columns: auto auto;
		grid-auto-rows: 1fr;
		/* justify-content: center; */
		/* align-items: center; */
		gap: 25px;
	}

	#gameboard-rack {
		align-self: flex-start;
	}

	/* TODO: move */

	#game-info {
		display: flex;
		flex-direction: column;
		gap: 20px;

		/* light white blue */
		background-color: #fff;

		width: 500px;
		min-height: 100%;

		border-radius: var(--border-radius);
		box-sizing: border-box;

		padding: 20px;

		user-select: text;
	}
	#players {
		display: grid;
		grid-template-columns: repeat(2, 1fr);
		gap: 10px;
	}
	.player-card {
		box-sizing: border-box;

		padding: 15px;
		border: 3px solid var(--grey-border);
		border-radius: var(--border-radius);

		background-color: #fff;
	}
	.player-card hr {
		margin: 10px 0 5px 0;
		border: none;
		border-bottom: 2px solid var(--grey-border);
	}
	.player-info {
		display: flex;
		align-items: center;
		gap: 10px;
	}
	.playing {
		background-color: var(--orange);
	}
	.player-info img {
		width: 40px;
		height: 40px;

		border-radius: var(--border-radius);
		border: 3px solid var(--grey-border);
	}
	.player-info div {
		display: flex;
		flex-direction: column;
	}
	.player-name {
		font-size: 1.1rem;
		font-weight: 500;
	}
	.player-elo {
		font-size: 0.95rem;
		font-weight: 400;
		color: #777;
	}
	.player-game-info {
		display: flex;
		justify-content: space-between;
		align-items: end;
	}
	.score {
		font-size: 2.4rem;
		font-weight: 600;
		color: #333;
		box-sizing: border-box;
	}
	.score-current {
		position: relative;
	}
	.score-added {
		position: absolute;
		top: 50%;
		left: 100%;
		transform: translateY(-50%);

		font-size: 1.3rem;
		font-weight: bold;
		color: #ff4040;

		animation: merge 0.5s ease-out;

		opacity: 0;
	}
	/* merge means it goes into score and disappears */
	@keyframes merge {
		0% {
			transform: translate(0%, -50%);
			opacity: 1;
		}
		50% {
			opacity: 0.1;
		}
		100% {
			transform: translate(-100%, -50%);
			opacity: 0;
		}
	}
	.time {
		font-size: 1.5rem;
		font-weight: 400;
		color: #444;

		float: right;
	}

	/* TILE BAG */
	#tile-bag {
		background-color: #fff;
		border-radius: var(--border-radius);
		border: 3px solid var(--grey-border);

		padding: 10px;
	}
	#tile-bag-name {
		display: inline;

		margin: 0;

		font-size: 1.1rem;
		font-weight: 500;
		color: #333;

		vertical-align: middle;
	}
	#letters-left {
		font-size: 1rem;
		font-weight: 400;
		color: #777;
	}
	#not-used {
		font-size: 1rem;
		font-weight: 400;
		color: #777;
	}
	#letters-in-pack {
		display: flex;
		row-gap: 5px;
		column-gap: 15px;

		flex-wrap: wrap;

		font-size: 1.1rem;
		font-weight: 500;
		color: #444;

		margin: 0;
		margin-top: 10px;
	}
	#letters-in-pack span {
		letter-spacing: 4px;
	}
	/* MOVE HISTORY */
	#history {
		background-color: #fff;
		border-radius: var(--border-radius);
		border: 3px solid var(--grey-border);

		padding: 10px;

		flex-grow: 1;
	}
	#history-heading {
		display: inline;

		margin: 0;

		font-size: 1.1rem;
		font-weight: 500;
		color: #333;
	}
	/* KRISKROS INFO */
	#kriskros-info {
		margin-top: auto;
		align-self: flex-end;

		font-size: 0.9rem;
		font-weight: 400;
		color: #333;
	}
</style>
