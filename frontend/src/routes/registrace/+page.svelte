<!-- 
	@file registrace/+page.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Registration page for Skrebl.cz

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	import { goto } from '$app/navigation';
	import logo from '$lib/images/skrebl.png';
	import eye from '$lib/images/icons/eye.svg';
	import eyeOff from '$lib/images/icons/eye-off.svg';
	import { userStore } from '$lib/stores/userStore.svelte';
	import { onMount } from 'svelte';

	onMount(() => {
		if (userStore.email) {
			// User is already logged in, redirect to homepage
			goto('/');
		}
	});

	let loading = false;
	let showPassword = false; // Add state for password visibility
	let errors = {
		nickname: '',
		email: '',
		password: '',
		general: ''
	};

	// Form validation state
	let touched = {
		nickname: false,
		email: false,
		password: false
	};

	// Toggle password visibility
	function togglePasswordVisibility() {
		showPassword = !showPassword;
	}

	async function handleFormSubmit(event) {
		event.preventDefault();

		const nickname = event.target.nickname.value;
		const email = event.target.email.value;
		const password = event.target.password.value;

		// Reset errors
		errors = {
			nickname: '',
			email: '',
			password: '',
			general: ''
		};

		// Client-side validation
		let isValid = true;

		if (!email) {
			errors.email = 'Email je povinný';
			isValid = false;
		} else if (!/^\S+@\S+\.\S+$/.test(email)) {
			errors.email = 'Neplatný formát emailu';
			isValid = false;
		}

		if (!nickname || nickname.length < 3) {
			errors.nickname = 'Přezdívka musí mít alespoň 3 znaky';
			isValid = false;
		} else if (nickname.length > 20) {
			errors.nickname = 'Přezdívka může mít maximálně 20 znaků';
			isValid = false;
		}

		if (!password) {
			errors.password = 'Heslo je povinné';
			isValid = false;
		} else if (password.length < 6) {
			errors.password = 'Heslo musí mít alespoň 6 znaků';
			isValid = false;
		}

		if (!isValid) return;

		// show loading spinner
		loading = true;

		try {
			const response = await fetch(`${import.meta.env.VITE_API_SERVER}/register/`, {
				method: 'POST',
				headers: {
					'Content-Type': 'application/json'
				},
				body: JSON.stringify({ nickname, email, password })
			});

			const data = await response.json();

			if (!response.ok) {
				// Handle specific API errors
				if (data.detail === 'Email already registered') {
					errors.general = 'Email je již zaregistrovaný';
					const detailLower = data.detail.toLowerCase();
					if (detailLower.includes('email')) {
						errors.email = 'Email je již používán';
					}
				} else if (data.detail === 'Nickname already taken') {
					errors.general = 'Přezdívka je již zaregistrovaná';
					const detailLower = data.detail.toLowerCase();
					if (detailLower.includes('nickname')) {
						errors.nickname = 'Přezdívka je již používána';
					}
				} else {
					errors.general = data.detail || 'Nastala chyba při registraci';
				}
			} else {
				// Success! Redirect to login page
				goto('/prihlaseni');
			}
		} catch (error) {
			console.error('Error:', error);
			errors.general = 'Nelze se připojit k serveru. Zkuste to prosím později.';
		} finally {
			// Hide loading spinner
			loading = false;
		}
	}

	function handleBlur(field) {
		touched[field] = true;
	}
</script>

<section>
	<div class="left">
		<a href="/">
			<img src={logo} alt="Logo Skrebl.cz" class="logo" />
		</a>
		<h2>Hrej Skrebl s námi!</h2>

		{#if errors.general}
			<div class="error-message general">{errors.general}</div>
		{/if}

		<form on:submit={handleFormSubmit}>
			<div class="form-group">
				<label for="nickname">Jakou chceš mít <b>přezdívku</b>? <i>*</i></label>
				<input
					type="text"
					id="nickname"
					name="nickname"
					required
					placeholder="např. Švejk123"
					class={touched.nickname && errors.nickname ? 'error' : ''}
					on:blur={() => handleBlur('nickname')}
				/>
				{#if touched.nickname && errors.nickname}
					<div class="error-message">{errors.nickname}</div>
				{/if}
			</div>

			<div class="form-group">
				<label for="email">Email: <i>*</i></label>
				<input
					type="email"
					id="email"
					name="email"
					required
					placeholder="jan@novak.cz"
					class={touched.email && errors.email ? 'error' : ''}
					on:blur={() => handleBlur('email')}
				/>
				{#if touched.email && errors.email}
					<div class="error-message">{errors.email}</div>
				{/if}
			</div>

			<div class="form-group">
				<label for="password">Heslo: <i>*</i></label>
				<div class="password-input-container">
					<input
						type={showPassword ? 'text' : 'password'}
						id="password"
						name="password"
						required
						class={touched.password && errors.password ? 'error' : ''}
						on:blur={() => handleBlur('password')}
					/>
					<button
						type="button"
						class="password-toggle"
						on:click={togglePasswordVisibility}
						aria-label={showPassword ? 'Skrýt heslo' : 'Zobrazit heslo'}
					>
						{#if showPassword}
							<img src={eye} alt="Zobrazit heslo" />
						{:else}
							<img src={eyeOff} alt="Skrýt heslo" />
						{/if}
					</button>
				</div>
				{#if touched.password && errors.password}
					<div class="error-message">{errors.password}</div>
				{/if}
			</div>

			<button type="submit" disabled={loading} id="submit-button">
				{#if loading}
					Registruji...
				{:else}
					Registrovat
				{/if}
			</button>

			<p>
				Již máte účet? <a href="/prihlaseni">Přihlásit se</a>
			</p>
		</form>
	</div>
	<div class="right">
		<h2>Vybuduj si respekt písmenko po písmenku.</h2>
		<p>
			Připoj se k tisícům hráčů, kteří denně trénují svou slovní zásobu a strategické myšlení.
			Skrebl je více než jen hra – je to způsob, jak zábavnou formou rozvíjet jazykové dovednosti a
			soutěžit s přáteli nebo náhodnými protihráči.
		</p>
		<div class="community">
			<div class="profile-pictures">
				<img src="profile1.jpg" alt="Profile 1" />
				<img src="profile2.jpg" alt="Profile 2" />
				<img src="profile3.jpg" alt="Profile 3" />
			</div>
			<div class="divider"></div>
			<p>Připoj se k naší komunitě!</p>
		</div>
	</div>
</section>

{#if loading}
	<div class="overlay">
		<div class="loading-spinner">
			<div class="spinner"></div>
			<p>Registruji uživatele...</p>
		</div>
	</div>
{/if}

<style>
	section {
		display: flex;
		justify-content: space-between;
		align-items: center;
		height: 100vh;
		width: 100%;
	}

	.left {
		max-width: 50%;
		min-width: 50%;
		height: 100%;
		display: flex;
		flex-direction: column;
		justify-content: center;
		align-items: center;
	}

	.left .logo {
		width: 300px;
		margin: 20px auto;
		display: block;
		padding: 10px;
	}

	.left h2 {
		font-size: 2.25rem;
		margin-bottom: 20px;
		font-weight: 700;
		text-align: center;
	}

	.left form {
		width: 70%;
	}

	.form-group {
		margin-bottom: 15px;
	}

	.left label {
		font-size: 1.2rem;
		font-weight: 600;
		margin-bottom: 5px;
		display: block;
		text-align: left;
		color: var(--text-color);
	}

	.left label i {
		color: red;
		font-size: 1.2rem;
		font-style: normal;
		font-weight: 900;
	}

	.left input {
		width: 100%;
		padding: 12px;
		margin: 5px 0;
		border: 1px solid #ccc;
		border-radius: 4px;
		box-sizing: border-box;
		font-size: 1.15rem;
	}

	.left input:focus {
		outline: none;
		border-color: var(--letter-green);
		box-shadow: 0 0 5px var(--letter-green);
	}

	.left input.error {
		border-color: #ff3e3e;
		box-shadow: 0 0 5px rgba(255, 62, 62, 0.5);
	}

	.error-message {
		color: #ff3e3e;
		font-size: 1rem;
		text-align: left;
		font-weight: 600;
	}

	.error-message.general {
		margin-bottom: 15px;
		padding: 10px;
		background-color: rgba(255, 62, 62, 0.1);
		border-radius: 4px;
		width: 70%;
		text-align: center;
	}

	.left #submit-button {
		width: 100%;
		padding: 10px;
		background-color: var(--letter-green);
		color: white;
		border: none;
		border-radius: 4px;
		cursor: pointer;
		font-size: 1.2rem;
		margin-top: 10px;
		transition: background-color 0.3s ease;
	}

	.left #submit-button:hover:not([disabled]) {
		background-color: #4caf50;
	}

	.left #submit-button[disabled] {
		background-color: #a5d6a7;
		cursor: not-allowed;
	}

	.left p {
		margin-top: 20px;
		font-size: 1.2rem;
		color: var(--text-color);
	}

	.left p a {
		color: var(--letter-green);
		font-weight: 600;
	}

	/* Password input container styles */
	.password-input-container {
		position: relative;
		width: 100%;
	}

	.password-input-container input {
		width: 100%;
		padding-right: 45px; /* Make room for the toggle button */
	}

	.password-toggle {
		position: absolute;
		right: 5px;
		top: 50%;
		transform: translateY(-50%);
		background: none;
		border: none;
		cursor: pointer;
		padding: 5px;
		font-size: 1.2rem;
		color: #666;
		transition: color 0.3s ease;

		display: flex;
	}

	.password-toggle:hover {
		color: var(--letter-green);
	}

	.password-toggle:focus {
		outline: 2px solid var(--letter-green);
		outline-offset: 2px;
	}

	.right {
		max-width: 50%;
		min-width: 50%;
		text-align: left;
		background-color: var(--letter-green);
		color: white;
		height: 100%;
		box-sizing: border-box;
		padding: 0 120px;
		display: flex;
		flex-direction: column;
		justify-content: center;
		align-items: flex-start;
	}

	.right h2 {
		font-size: 2.5rem;
		margin-bottom: 5px;
		font-weight: 900;
	}

	.right p {
		font-size: 1.3rem;
		font-weight: 400;
		line-height: 1.5;
	}

	.right .community {
		display: flex;
		justify-content: center;
		align-items: center;
		gap: 15px;
		margin-top: 20px;
	}

	.right .community .divider {
		width: 1px;
		height: 30px;
		background-color: #aaa;
	}

	.right .community p {
		color: #ddd;
		font-size: 1.2rem;
	}

	.right .profile-pictures {
		display: flex;
		justify-content: center;
		align-items: center;
		margin-left: 15px;
	}

	.right .profile-pictures img {
		width: 45px;
		height: 45px;
		border-radius: 50%;
		margin-left: -15px;
	}

	/* Loading overlay styles */
	.overlay {
		position: fixed;
		top: 0;
		left: 0;
		width: 100%;
		height: 100%;
		background-color: rgba(0, 0, 0, 0.5);
		display: flex;
		justify-content: center;
		align-items: center;
		z-index: 1000;
	}

	.loading-spinner {
		background-color: white;
		padding: 30px;
		border-radius: 8px;
		text-align: center;
		box-shadow: 0 4px 12px rgba(0, 0, 0, 0.2);
	}

	.spinner {
		border: 4px solid #f3f3f3;
		border-top: 4px solid var(--letter-green);
		border-radius: 50%;
		width: 40px;
		height: 40px;
		margin: 0 auto 15px auto;
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		0% {
			transform: rotate(0deg);
		}
		100% {
			transform: rotate(360deg);
		}
	}

	@media (max-width: 1200px) {
		.right {
			padding: 0 40px;
		}
		form {
			width: 90% !important;
		}
	}

	@media (max-width: 900px) {
		section {
			flex-direction: column;
			height: auto;
		}
		.left,
		.right {
			max-width: 100%;
			min-width: 100%;
			height: auto;
		}
		.left h2,
		.right h2 {
			font-size: 2rem;
		}
		.left p,
		.right p {
			font-size: 1.1rem;
			line-height: 1.4;
		}
	}
</style>
