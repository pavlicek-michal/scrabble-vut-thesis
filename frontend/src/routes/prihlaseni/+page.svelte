<script>
	import { goto } from '$app/navigation';
	import { userStore } from '$lib/stores/userStore.svelte';
	import { onMount } from 'svelte';
	import logo from '$lib/images/skrebl.png';

	/* TODO: Show errors on wrong form submission */

	function handleFormSubmit(event) {
		event.preventDefault(); // Prevent the default form submission

		const email = event.target.email.value;
		const password = event.target.password.value;

		// Perform validation and send data to the server
		if (email && password) {
			console.log('Form submitted:', { email, password });
			// Here you can add your logic to send the data to the server
			fetch(`${import.meta.env.VITE_API_SERVER}/login/`, {
				method: 'POST',
				headers: {
					'Content-Type': 'application/x-www-form-urlencoded'
				},
				// OAUTH2
				body: new URLSearchParams({
					username: email,
					password: password
				}),
				credentials: 'include'
			})
				.then((response) => {
					console.log(response);
					if (!response.ok) {
						throw new Error('Network response was not ok');
					}
					return response.json();
				})
				.then((data) => {
					console.log('Logged in:', data);
					userStore.nickname = data.user.nickname;
					userStore.email = data.user.email;
					userStore.id = data.user.id;
					userStore.avatar = data.user.avatar;
					console.log('User store updated:', userStore);
					localStorage.setItem('nickname', data.user.nickname);
					localStorage.setItem('email', data.user.email);
					localStorage.setItem('id', data.user.id);
					localStorage.setItem('avatar', data.user.avatar);

					goto('/');
				})
				.catch((error) => {
					console.error('Error:', error);
				});
		} else {
			alert('Prosím vyplňte všechna pole.');
		}
	}
</script>

<section>
	<div class="left">
		<a href="/">
			<img src={logo} alt="Logo Skrebl.cz" class="logo" />
		</a>
		<h2>Přihlášení</h2>
		<form onsubmit={handleFormSubmit}>
			<label for="email">Email: <i>*</i></label>
			<input type="email" id="email" name="email" required placeholder="jan@novak.cz" />

			<label for="password">Heslo: <i>*</i></label>
			<input type="password" id="password" name="password" required />

			<button type="submit">Přihlásit se</button>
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
	.left button:hover {
		background-color: #4caf50;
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
</style>
