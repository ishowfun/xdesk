import axios from 'axios';
import type { AuthResponse, Device, DeviceRegisterResponse } from '../types';

// 默认使用生产服务器，可在设置中修改
const BASE_URL = localStorage.getItem('xdesk_server_url') || 'http://8.154.33.65:25599';

export const apiClient = axios.create({
  baseURL: BASE_URL,
  timeout: 10000,
  headers: {
    'Content-Type': 'application/json',
  },
});

// 请求拦截器：添加 token
apiClient.interceptors.request.use((config) => {
  const token = localStorage.getItem('xdesk_token');
  if (token) {
    config.headers.Authorization = `Bearer ${token}`;
  }
  return config;
});

// 响应拦截器：处理 401
apiClient.interceptors.response.use(
  (response) => response,
  (error) => {
    if (error.response?.status === 401) {
      localStorage.removeItem('xdesk_token');
      window.location.href = '/login';
    }
    return Promise.reject(error);
  }
);

export const authAPI = {
  register: (data: { username: string; password: string; email?: string }) =>
    apiClient.post<AuthResponse>('/api/register', data),

  login: (data: { username: string; password: string }) =>
    apiClient.post<AuthResponse>('/api/login', data),
};

export const deviceAPI = {
  register: (data: { device_name: string; platform: string }) =>
    apiClient.post<DeviceRegisterResponse>('/api/device/register', data),

  list: () =>
    apiClient.get<Device[]>('/api/devices'),

  verify: (data: { device_id: string; password: string }) =>
    apiClient.post<{ connection_token: string }>('/api/device/verify', data),
};
