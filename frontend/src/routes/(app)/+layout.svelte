<!-- 
	@file (app)/+layout.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Layout of the application
	@details It contains the sidebar with the logo and links to the main page, settings and logout.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	// load user from local storage to store
	import { userStore } from '$lib/stores/userStore.svelte';
	import { onMount } from 'svelte';
	import './global.css';
	import logo from '$lib/images/skrebl.png';
	import Toasts from '$lib/components/Toasts.svelte';

	let { data } = $props();

	// The JWT is valid, so we can load the user data from the server
	if (data.user) {
		userStore.nickname = data.user.nickname;
		userStore.email = data.user.email;
		userStore.id = data.user.id;
	}
</script>

<!-- svelte-ignore slot_element_deprecated -->
<main>
	<div class="sidebar">
		<a href="/">
			<img src={logo} alt="Logo Skrebl.cz" class="logo" />
		</a>

		<a href="/">Domů</a>

		<div class="down-section">
			<a href="/nastaveni">Nastavení</a>
			<a href="/odhlasit">Odhlásit se</a>
		</div>
	</div>

	<slot />
</main>

<Toasts />

<style>
	main {
		display: flex;
		min-height: 100vh;
		background: linear-gradient(to bottom, #ffffff 0%, #e8f1f5 100%);
		color: white;
	}
	/* Sidebar */
	.sidebar {
		min-width: 150px;
		max-width: 150px;
		padding: 20px 10px;
		box-sizing: border-box;
		display: flex;
		justify-content: space-between;
		flex-direction: column;
		align-items: center;
		gap: 10px;
		border-right: 1px solid #ccc;
	}
	.sidebar img.logo {
		width: 100%;
	}
	.sidebar a {
		width: 100%;
		text-align: center;
		font-size: 1.2rem;
		text-decoration: none;
		color: #333;
		box-sizing: border-box;
		border-radius: 5px;
		transition:
			background-color 0.3s,
			color 0.3s;
		display: flex;
		justify-content: center;
		align-items: center;
		gap: 5px;
	}

	.sidebar a:hover {
		background-color: #f0f0f0;
		color: black;
	}

	.sidebar .down-section {
		margin-top: auto;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	/* logo is top center, rest is hidden behind hamburger menu */
	@media (max-width: 768px) {
		.sidebar {
			position: absolute;
			top: 0;
			left: -100%;
			width: 100%;
			height: 100vh;
			background-color: white;
			transition: left 0.3s ease-in-out;
		}
		.sidebar.open {
			left: 0;
		}
		.sidebar a {
			font-size: 1.5rem;
			padding: 10px;
		}
	}
</style>
