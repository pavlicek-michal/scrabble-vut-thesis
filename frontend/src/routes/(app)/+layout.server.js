// sends cookie to 127.0.0.1:8000/me/
export async function load({ fetch, cookies }) {
	const cookieHeader = cookies.get('access_token');
	const apiServer = import.meta.env.VITE_API_SERVER;

	if (!cookieHeader) {
		return {
			user: null
		};
	}

	const response = await fetch(apiServer + '/me/', {
		method: 'GET',
		headers: {
			'Content-Type': 'application/x-www-form-urlencoded',
			...(cookieHeader && { Cookie: `access_token=${cookieHeader}` }) // Include the cookie if it exists
		}
	})
		.then((response) => {
			if (response.ok) {
				return response.json();
			} else {
				return {
					user: null
				};
			}
		})
		.catch((error) => {
			console.error('There has been a problem with your fetch operation:', error);
			return {
				user: null
			};
		});

	if (response) {
		return {
			user: response
		};
	}
}
