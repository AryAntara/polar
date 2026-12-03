export const load = async ({ fetch }) => {
	const res = await fetch('/api/v1/users');
	return { users: res.ok ? await res.json() : [] };
};
