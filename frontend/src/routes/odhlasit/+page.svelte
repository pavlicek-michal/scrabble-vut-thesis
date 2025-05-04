<!-- 
	@file odhlasit/+page.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Logout page for Skrebl.cz

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	import { browser } from '$app/environment';
	import { goto } from '$app/navigation';
	import { userStore } from '$lib/stores/userStore.svelte';
	import { onMount } from 'svelte';

	onMount(() => {
		userStore.nickname = null;
		userStore.avatar = null;
		userStore.id = null;
		userStore.email = null;

		goto('/');
	});
</script>
