<!-- 
	@file src/lib/components/UserHeader.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Component for displaying user information in the header of the application.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	import { userStore } from '$lib/stores/userStore.svelte';
	import { goto } from '$app/navigation';
</script>

<!-- This is the box that is present in the non-game pages showing user name -->
<div class="header">
	<div class="user-info">
		<img
			src={userStore.avatar
				? userStore.avatar
				: 'https://upload.wikimedia.org/wikipedia/commons/thumb/5/59/User-avatar.svg/2048px-User-avatar.svg.png'}
			alt="Guest Icon"
		/>
		<span id="nickname">{userStore.nickname}</span>
	</div>
	<div class="user-actions">
		<button class="logout-btn" onclick={() => goto('/odhlasit')}>
			<img src="log-out.svg" alt="" />
		</button>
		<button class="settings-btn" onclick={() => goto('/nastaveni')}>
			<img src="settings.svg" alt="" />
		</button>
	</div>
</div>

<style>
	/* Header */
	.header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 12px 20px;
		border-radius: 5px;

		color: black;

		border: 1px solid #ccc;

		width: 100%;
		box-sizing: border-box;
	}
	.header .user-info {
		display: flex;
		align-items: center;
		gap: 12px;
	}
	.header .user-info img {
		width: 40px;
		height: 40px;
		border-radius: var(--border-radius);
	}
	.header .user-info #nickname {
		font-size: 1.4rem;
		font-weight: 700;
	}
	.header .user-actions {
		display: flex;
		gap: 0px;
	}
	.header .user-actions button {
		background: none;
		border: none;
		cursor: pointer;
	}
	.header .user-actions button img {
		width: 24px;
		height: 24px;
	}
	.header .user-actions button:hover {
		background-color: #f0f0f0;
		border-radius: 5px;
	}
</style>
