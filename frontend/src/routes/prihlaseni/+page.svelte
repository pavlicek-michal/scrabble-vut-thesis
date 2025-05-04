<!-- 
	@file prihlaseni/+page.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Login page for Skrebl.cz

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	import { goto } from '$app/navigation';
	import { userStore } from '$lib/stores/userStore.svelte';
	import { onMount } from 'svelte';
	import logo from '$lib/images/skrebl.png';

	let loading = false;
	let errors = {
		email: '',
		password: '',
		general: ''
	};

	let touched = {
		email: false,
		password: false
	};

	// Check if user is already logged in
	onMount(() => {
		if (userStore.email) {
			// User is already logged in, redirect to homepage
			goto('/');
		}
	});

	async function handleFormSubmit(event) {
		event.preventDefault();

		const email = event.target.email.value;
		const password = event.target.password.value;

		// Reset errors
		errors = {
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

		if (!password) {
			errors.password = 'Heslo je povinné';
			isValid = false;
		}

		if (!isValid) return;

		// Set loading state
		loading = true;

		try {
			const response = await fetch(`${import.meta.env.VITE_API_SERVER}/login/`, {
				method: 'POST',
				headers: {
					'Content-Type': 'application/x-www-form-urlencoded'
				},
				body: new URLSearchParams({
					username: email,
					password: password
				}),
				credentials: 'include'
			});

			if (!response.ok) {
				const errorData = await response.json();
				errors.general = errorData.detail || 'Neplatné přihlašovací údaje';
				if (errorData.detail === 'Incorrect email or password') {
					errors.general = 'Nesprávný email nebo heslo';
				}
			} else {
				const data = await response.json();

				// Update user store and localStorage
				userStore.nickname = data.user.nickname;
				userStore.email = data.user.email;
				userStore.id = data.user.id;
				userStore.avatar = data.user.avatar;

				localStorage.setItem('nickname', data.user.nickname);
				localStorage.setItem('email', data.user.email);
				localStorage.setItem('id', data.user.id);
				localStorage.setItem('avatar', data.user.avatar);

				goto('/');
			}
		} catch (error) {
			console.error('Error:', error);
			errors.general = 'Nelze se připojit k serveru. Zkuste to prosím později.';
		} finally {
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
		<h2>Přihlášení</h2>

		{#if errors.general}
			<div class="error-message general">{errors.general}</div>
		{/if}

		<form on:submit={handleFormSubmit}>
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
				<input
					type="password"
					id="password"
					name="password"
					required
					class={touched.password && errors.password ? 'error' : ''}
					on:blur={() => handleBlur('password')}
				/>
				{#if touched.password && errors.password}
					<div class="error-message">{errors.password}</div>
				{/if}
			</div>

			<button type="submit" disabled={loading}>
				{#if loading}
					Přihlašuji...
				{:else}
					Přihlásit se
				{/if}
			</button>

			<p>
				Nemáte účet? <a href="/registrace">Registrovat se</a>
			</p>
		</form>
	</div>
	<div class="right">
		<h2>Zpátky ve hře, zpátky ve formě.</h2>
		<p>Přihlas se a dokaž, že patříš mezi slovní mistry. Soupeři už netrpělivě čekají!</p>
	</div>
</section>

{#if loading}
	<div class="overlay">
		<div class="loading-spinner">
			<div class="spinner"></div>
			<p>Přihlašuji...</p>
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
		font-size: 0.9rem;
		margin-top: 4px;
		text-align: left;
	}

	.error-message.general {
		margin-bottom: 15px;
		padding: 10px;
		background-color: rgba(255, 62, 62, 0.1);
		border-radius: 4px;
		width: 70%;
		text-align: center;
	}

	.left button {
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

	.left button:hover:not([disabled]) {
		background-color: #4caf50;
	}

	.left button[disabled] {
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
