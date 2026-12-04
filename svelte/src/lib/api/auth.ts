// Same-origin path. Vite proxies /api to BACKEND_URL in dev; production should
// use a reverse proxy for the same path.
const API_URL = '/api/v1';

export type User = {
	username: string;
	name: string;
	email: string;
};

type ApiResponse<T> = {
	success: boolean;
	message: string;
	data: T | null;
	errors?: Record<string, string> | null;
};

export class ApiError extends Error {
	constructor(
		public status: number,
		message: string,
		public errors?: Record<string, string> | null
	) {
		super(message);
	}
}

async function request<T>(path: string, init?: RequestInit, fetchImpl: typeof fetch = fetch): Promise<T> {
	const res = await fetchImpl(`${API_URL}${path}`, {
		credentials: 'include', // send the session cookie
		headers: { 'Content-Type': 'application/json' },
		...init
	});
	const body = (await res.json().catch(() => null)) as ApiResponse<T> | null;
	if (!res.ok || !body?.success) {
		throw new ApiError(res.status, body?.message ?? 'Terjadi kesalahan', body?.errors);
	}
	return body.data as T;
}

export type RegisterBody = {
	username: string;
	name: string;
	email: string;
	password: string;
	confirm_password: string;
};

export type LoginBody = {
	username: string;
	password: string;
};

export const register = (body: RegisterBody) =>
	request<User>('/auth/register', { method: 'POST', body: JSON.stringify(body) });

export const login = (body: LoginBody) =>
	request<User>('/auth/login', { method: 'POST', body: JSON.stringify(body) });

export const logout = () => request<null>('/auth/logout', { method: 'POST' });

export const me = (fetchImpl?: typeof fetch) => request<User>('/auth/me', undefined, fetchImpl);
