import { create } from 'zustand';
import { persist } from 'zustand/middleware';
import { authAPI } from '../api/client';

interface AuthState {
  token: string | null;
  userId: number | null;
  isAuthenticated: boolean;

  login: (username: string, password: string) => Promise<void>;
  register: (username: string, password: string, email?: string) => Promise<void>;
  logout: () => void;
}

export const useAuthStore = create<AuthState>()(
  persist(
    (set) => ({
      token: null,
      userId: null,
      isAuthenticated: false,

      login: async (username, password) => {
        const response = await authAPI.login({ username, password });
        const { token, user_id } = response.data;
        localStorage.setItem('xdesk_token', token);
        set({ token, userId: user_id, isAuthenticated: true });
      },

      register: async (username, password, email) => {
        const response = await authAPI.register({ username, password, email });
        const { token, user_id } = response.data;
        localStorage.setItem('xdesk_token', token);
        set({ token, userId: user_id, isAuthenticated: true });
      },

      logout: () => {
        localStorage.removeItem('xdesk_token');
        set({ token: null, userId: null, isAuthenticated: false });
      },
    }),
    {
      name: 'xdesk-auth',
      partialize: (state) => ({ token: state.token, userId: state.userId }),
    }
  )
);
