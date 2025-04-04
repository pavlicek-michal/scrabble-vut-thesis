<script>
	import logo from '$lib/images/skrebl.png';

	/* TODO: Show errors on wrong form submission */

	function handleFormSubmit(event) {
		event.preventDefault(); // Prevent the default form submission

		const nickname = event.target.nickname.value;
		const email = event.target.email.value;
		const password = event.target.password.value;

		// Perform validation and send data to the server
		if (nickname && email && password) {
			console.log('Form submitted:', { nickname, email, password });
			// Here you can add your logic to send the data to the server
			fetch(`${import.meta.env.VITE_API_SERVER}/register/`, {
				method: 'POST',
				headers: {
					'Content-Type': 'application/json'
				},
				body: JSON.stringify({ nickname, email, password })
			})
				.then((response) => {
					if (!response.ok) {
						throw new Error('Network response was not ok');
					}
					return response.json();
				})
				.then((data) => {
					window.location.href = '/prihlaseni';
				})
				.catch((error) => {
					console.error('Error:', error);
					alert('Nastala chyba při registraci.');
				});
		} else {
			alert('Prosím vyplňte všechna pole.');
		}
	}
</script>

<!-- Two sided register form. On the left there are the input fields (Přezdívka, Email, Heslo), on the right is some text -->
<section>
	<div class="left">
		<a href="/">
			<img src={logo} alt="Logo Skrebl.cz" class="logo" />
		</a>
		<h2>Hrej Skrebl s námi!</h2>
		<form onsubmit={handleFormSubmit}>
			<label for="nickname">Jakou chceš mít <b>přezdívku</b>? <i>*</i></label>
			<input type="text" id="nickname" name="nickname" required placeholder="např. Švejk123" />

			<label for="email">Email: <i>*</i></label>
			<input type="email" id="email" name="email" required placeholder="jan@novak.cz" />

			<label for="password">Heslo: <i>*</i></label>
			<input type="password" id="password" name="password" required />

			<button type="submit">Registrovat</button>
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
