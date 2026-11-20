export interface User {
  id: number;
  username: string;
  email?: string;
}

export interface Device {
  id: number;
  device_id: string;
  device_name: string;
  platform: 'windows' | 'macos' | 'android';
  last_online?: string;
  created_at: string;
}

export interface AuthResponse {
  token: string;
  user_id: number;
}

export interface DeviceRegisterResponse {
  device_id: string;
  device_password: string;
}

export interface ConnectionStatus {
  connected: boolean;
  latency?: number;
  bitrate?: number;
  fps?: number;
}
