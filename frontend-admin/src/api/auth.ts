import api from './index'

export interface LoginParams {
  username: string
  password: string
}

export interface TokenResponse {
  token: string
  token_type: string
  expires_in: number
}

export interface UserInfo {
  id: string
  username: string
  email: string | null
  role: string
  is_active: boolean
}

export interface RegisterParams {
  username: string
  password: string
  email?: string
  role?: string
}

export interface UpdateUserParams {
  email?: string
  role?: string
  is_active?: boolean
  password?: string
}

export const authApi = {
  login: (params: LoginParams) =>
    api.post<any, { data: TokenResponse }>('/auth/login', params),

  getMe: () =>
    api.get<any, { data: UserInfo }>('/auth/me'),

  register: (params: RegisterParams) =>
    api.post<any, { data: UserInfo }>('/auth/register', params),

  listUsers: (params?: { page?: number; page_size?: number; keyword?: string }) =>
    api.get<any, { data: { items: UserInfo[]; total: number; page: number; page_size: number } }>('/users', { params }),

  updateUser: (id: string, params: UpdateUserParams) =>
    api.put<any, { data: UserInfo }>(`/users/${id}`, params),

  deleteUser: (id: string) =>
    api.delete<any, { data: null }>(`/users/${id}`),
}
