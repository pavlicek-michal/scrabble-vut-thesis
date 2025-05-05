<!-- 
	@file src/lib/components/GameInfo.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Component for displaying game information in the sidebar
	@details This component is used in the game view to display player information, letter bag, and move history.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	// This component is the sidebar during the game including
	// player information, letter bag, and move history.

	const { gameInfo } = $props();

	// Maps the string to a format with capital letters after parentheses
	const mapString = (str) => str.replace(/\((.)/g, (_, c) => '(' + c.toUpperCase());
</script>

<section class="game-sidebar">
	<div class="player-list">
		<div class="player-card player-one" class:active={gameInfo?.yourTurn}>
			<div class="player-details">
				<img src={gameInfo?.playerOne?.profilePicture} alt="" width="40" />
				<div>
					<span class="player-name">{gameInfo?.playerOne?.name}</span>
				</div>
			</div>
			<hr />
			<div class="player-stats">
				<div class="score-display">
					<span class="score-value player-one-score">{gameInfo?.playerOne?.points}</span>
					<span class="score-bonus player-one-bonus">
						+{gameInfo?.playerOne?.pointsRound}
					</span>
				</div>
				<span class="timer player-one-time">
					{gameInfo?.playerOne?.timeRemaining}
				</span>
			</div>
		</div>
		<div class="player-card player-two" class:active={!gameInfo?.yourTurn}>
			<div class="player-details">
				<img src={gameInfo?.playerTwo?.profilePicture} alt="" width="40" />
				<div>
					<span class="player-name">{gameInfo?.playerTwo?.name}</span>
				</div>
			</div>
			<hr />
			<div class="player-stats">
				<div class="score-display">
					<span class="score-value player-two-score">{gameInfo?.playerTwo?.points}</span>
				</div>
				<span class="timer player-two-time">
					{gameInfo?.playerTwo?.timeRemaining}
				</span>
			</div>
		</div>
	</div>
	<div class="letter-bag">
		<div class="card-header">
			<img
				src="https://cdn-icons-png.flaticon.com/512/2662/2662503.png"
				alt=""
				class="icon"
				width="24"
			/>
			<p class="bag-title">
				Vak s písmeny (<span class="letters-remaining"
					>{Math.max(gameInfo?.letters?.letterBag?.replaceAll(' ', '').length - 7, 0)}</span
				>):
			</p>
		</div>
		<hr />
		<span class="remaining-letters">
			Zbývající písmena (<span class="vowels-remaining">
				{gameInfo?.letters?.letterBag?.replaceAll(' ', '').match(/[AEIOUYÝÍÝÁÉĚŮÚÓ]/gi)?.length ||
					0}
			</span>
			samohlásek,
			<span class="consonants-remaining">
				{gameInfo?.letters?.letterBag?.replaceAll(' ', '').match(/[BCDFGHJKLMNPQRSTVXZŽŠČŘĎŤŇ]/gi)
					?.length || 0}
			</span>
			souhlásek,
			<span class="jokers-remaining">
				{gameInfo?.letters?.letterBag?.replaceAll(' ', '').match(/[*]/g)?.length || 0}
			</span>
			{gameInfo?.letters?.letterBag?.replaceAll(' ', '').match(/[*]/g)?.length == 0
				? 'žolíků'
				: gameInfo?.letters?.letterBag?.replaceAll(' ', '').match(/[*]/g)?.length == 1
					? 'žolík'
					: 'žolíci'}):
		</span>
		<br />
		<p class="letter-distribution">
			{gameInfo?.letters?.letterBag}
		</p>
	</div>
	<div class="move-history">
		<div class="card-header">
			<img
				src="https://cdn-icons-png.flaticon.com/512/3503/3503786.png"
				alt=""
				class="icon"
				width="24"
			/>
			<p class="history-title">Historie tahů</p>
		</div>
		<hr />
		<div class="move-history-list">
			{#if gameInfo?.moveHistory.length == 0}
				<p class="move-history-empty">Žádné tahy zatím nebyly.</p>
			{/if}
			{#if gameInfo?.moveHistory}
				{#each Array.from(gameInfo?.moveHistory).reverse() as move}
					<div class="move-history-item">
						<span class="move-history-order">{move.order}.</span>
						<span class="move-history-player">{move.player}</span>
						{#if move.moveType == 'PLAY' || !move.moveType}
							<span class="move-history-word">{mapString(move.word)}</span>
							<span class="move-history-coords">{move.coords}</span>
							<span class="move-history-points"> +{move.points}</span>
						{:else if move.moveType == 'PASS'}
							<span class="move-history-word">PASS</span>
						{:else if move.moveType == 'EXCHANGE'}
							<span class="move-history-word">VÝMĚNA PÍSMEN</span>
						{:else if move.moveType == 'RESIGN'}
							<span class="move-history-word">VZDÁNÍ</span>
						{:else if move.moveType == 'GAME_OVER'}
							<span class="move-history-word">KONEC HRY</span>
						{/if}
						{#if move?.bonusPoints > 0}
							<span class="move-history-bonus">{move.bonusPoints}</span>
						{/if}
					</div>
				{/each}
			{/if}
		</div>
	</div>
	<div class="game-metadata">Scrabble • Varianta PLUS</div>
</section>

<section id="mobile-score">
	<div id="player-one" class="player">
		<div class="player-details">
			<img src={gameInfo?.playerOne?.profilePicture} alt="" width="40" />
			<div class="player-info">
				<div>
					<span class="player-name">{gameInfo?.playerOne?.name}</span>
					<span class="score-bonus player-one-bonus">
						+{gameInfo?.playerOne?.pointsRound}
					</span>
				</div>
				<div class="player-score">
					<span class="score-value player-one-score">{gameInfo?.playerOne?.points}</span>
					<span class="score-bonus player-one-bonus">
						+{gameInfo?.playerOne?.pointsRound}
					</span>
				</div>
			</div>
		</div>
	</div>
	<div id="player-two" class="player">
		<div class="player-details">
			<img src={gameInfo?.playerTwo?.profilePicture} alt="" width="40" />
			<div class="player-info">
				<div>
					<span class="player-name">{gameInfo?.playerTwo?.name}</span>
				</div>
				<div class="player-score">
					<span class="score-value player-one-score">{gameInfo?.playerTwo?.points}</span>
					<span class="score-bonus player-two-bonus">
						+{gameInfo?.playerTwo?.pointsRound}
					</span>
				</div>
			</div>
		</div>
	</div>
</section>

<style>
	#mobile-score {
		display: none;
	}
	.score-bonus {
		position: absolute;
		top: 50%;
		left: calc(100% + 8px);
		transform: translateY(-50%);
		font-size: 1.3rem;
		font-weight: bold;
		color: #ff4040;
		/* animation: merge 0.5s ease-out;
		opacity: 0; */
	}
	.game-sidebar {
		display: flex;
		flex-direction: column;
		gap: 20px;
		background-color: #fff;
		width: 500px;
		min-height: 100%;
		border-radius: var(--border-radius);
		box-sizing: border-box;
		padding: 20px;
		user-select: text;

		max-height: 600px;
	}
	.player-list {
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
	.player-details {
		display: flex;
		align-items: center;
		gap: 10px;
	}
	.active {
		background-color: var(--primary) !important;
	}
	.player-details img {
		width: 40px;
		height: 40px;
		border-radius: var(--border-radius);
		border: 3px solid var(--grey-border);

		object-fit: cover;
	}
	.player-details div {
		display: flex;
		flex-direction: column;
	}
	.player-name {
		font-size: 1.1rem;
		font-weight: 500;
		color: #333;
	}
	.player-rating {
		font-size: 0.95rem;
		font-weight: 400;
		color: #777;
	}
	.player-stats {
		display: flex;
		justify-content: space-between;
		align-items: end;
	}
	.score-value {
		font-size: 2.4rem;
		font-weight: 600;
		color: #333;
	}
	.score-display {
		position: relative;
	}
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
	.timer {
		font-size: 1.5rem;
		font-weight: 400;
		color: #444;
		float: right;
	}

	.letter-bag {
		background-color: #fff;
		border-radius: var(--border-radius);
		border: 3px solid var(--grey-border);
		padding: 10px;
	}
	.bag-title {
		display: inline;
		margin: 0;
		font-size: 1.1rem;
		font-weight: 500;
		color: #333;
		vertical-align: middle;
	}
	.card-header {
		display: flex;
		align-items: center;
		gap: 10px;
	}
	.remaining-letters {
		font-size: 1rem;
		font-weight: 400;
		color: #777;
	}
	.letter-distribution {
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
	.move-history {
		background-color: #fff;
		border-radius: var(--border-radius);
		border: 3px solid var(--grey-border);
		padding: 10px;
		flex-grow: 1;
	}
	.history-title {
		display: inline;
		margin: 0;
		font-size: 1.1rem;
		font-weight: 500;
		color: #333;
	}
	.move-history {
		display: flex;
		flex-direction: column;
		max-height: 100%;
		overflow: hidden;
	}
	hr {
		padding: 0;
		margin: 10px 0;
	}
	.move-history-list {
		display: flex;
		flex-direction: column;
		gap: 5px;
		overflow: auto;
	}
	.move-history-item {
		display: flex;
		align-items: center;
		gap: 10px;
		font-size: 18px;
		font-weight: 400;
		color: #444;
	}
	.move-history-item:first-child {
		color: var(--letter-green);
		font-weight: 500;
	}
	.game-metadata {
		margin-top: auto;
		align-self: flex-end;
		font-size: 0.9rem;
		font-weight: 400;
		color: #333;
	}

	@media (max-width: 1300px) {
		.game-sidebar {
			width: 100%;
			max-width: 400px;
			padding: 15px;
		}
		.player-card {
			padding: 10px;
		}
		.player-name {
			font-size: 1rem;
		}
		.player-rating {
			font-size: 0.8rem;
		}
		.score-value {
			font-size: 2rem;
		}
		.bag-title {
			font-size: 1rem;
		}
		.remaining-letters {
			font-size: 0.9rem;
		}
		.move-history-item {
			font-size: 16px;
			gap: 5px;
			padding: 5px;
			border-radius: var(--border-radius);
			background-color: #f9f9f9;
			border: 2px solid var(--grey-border);
			cursor: pointer;
			user-select: none;
			box-sizing: border-box;
			width: calc(100% - 20px);
			margin-left: auto;
			margin-right: auto;
			text-align: center;
			text-overflow: ellipsis;
			max-width: calc(100% - 20px);
			word-break: break-word;
			line-height: 1.4em;
		}
	}
	@media (max-width: 1200px) {
		.game-sidebar {
			display: none;
		}
		#mobile-score {
			position: fixed;
			top: 0;
			left: 150px;

			display: flex;
			width: calc(100% - 150px);
			max-width: 100%;
			box-sizing: border-box;
		}
		#mobile-score .player {
			box-sizing: border-box;
			padding: 5px;
			border: 3px solid var(--grey-border);
			background-color: #fff;
			width: 100%;
		}
		.player-score {
			position: relative;
			width: fit-content;

			line-height: 2rem;
		}
		.score-value {
			width: fit-content;
		}
		.score-bonus {
			font-size: 1rem;
		}
	}
	@media (max-width: 768px) {
		#mobile-score {
			left: 0;
			width: 100%;
		}
	}
</style>
