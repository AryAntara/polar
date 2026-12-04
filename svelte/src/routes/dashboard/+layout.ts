import { redirect } from '@sveltejs/kit';

import { ApiError, me, type User } from '#lib/api/auth.ts';

export const ssr = false;

export const load = async ({ fetch }): Promise<{ user: User }> => {
	try {
		return { user: await me(fetch) };
	} catch (error) {
		if (error instanceof ApiError && error.status !== 401) throw error;
		throw redirect(302, '/auth/login');
	}
};
