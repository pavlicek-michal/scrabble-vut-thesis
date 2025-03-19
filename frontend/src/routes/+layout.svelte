<!-- <aside class="sidebar">
	<div class="nav-item">
		<span class="icon">🏠</span>
		<span class="text">Domů</span>
	</div>
	<div class="nav-item">
		<span class="icon"> 🎮 </span>
		<span class="text">Hrát</span>
	</div>
	<div class="nav-item">
		<span class="icon">⚙️</span>
		<span class="text">Nastavko</span>
	</div>
</aside>
 -->
<slot />

<style>
	.sidebar {
		width: 90px;
		height: 100vh;
		background: var(--bg-color);

		transition: width 0.3s ease;
		overflow: hidden;
		position: fixed;
		left: 0;
		top: 0;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 50px;

		padding-top: 20px;
		border-right: 2px solid var(--primary);
	}

	.nav-item {
		padding: 5px;
		display: flex;
		align-items: center;
		gap: 10px;
		cursor: pointer;
		transition: background 0.2s ease;

		width: 50px;
		height: 50px;

		border-radius: var(--border-radius);
		background-color: var(--primary);
		position: relative;
	}

	.nav-item:hover {
		background: orange;
	}

	.icon {
		font-size: 30px;
		transition: opacity 0.3s ease;

		position: absolute;
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);
	}

	.text {
		transition: opacity 0.3s ease;

		position: absolute;
		top: 100%;
		left: 50%;
		transform: translateX(-50%);

		font-weight: 500;
		font-size: 16px;
		text-align: center;
	}
</style>
