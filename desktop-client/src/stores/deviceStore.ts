import { create } from 'zustand';
import type { Device } from '../types';
import { deviceAPI } from '../api/client';

interface DeviceState {
  devices: Device[];
  currentDevice: Device | null;
  myDeviceId: string | null;
  myDevicePassword: string | null;

  fetchDevices: () => Promise<void>;
  setCurrentDevice: (device: Device | null) => void;
  registerMyDevice: (name: string) => Promise<void>;
}

export const useDeviceStore = create<DeviceState>((set) => ({
  devices: [],
  currentDevice: null,
  myDeviceId: localStorage.getItem('xdesk_device_id'),
  myDevicePassword: localStorage.getItem('xdesk_device_password'),

  fetchDevices: async () => {
    const response = await deviceAPI.list();
    set({ devices: response.data });
  },

  setCurrentDevice: (device) => {
    set({ currentDevice: device });
  },

  registerMyDevice: async (name) => {
    const platform = navigator.platform.includes('Win')
      ? 'windows'
      : navigator.platform.includes('Mac')
      ? 'macos'
      : 'android';

    const response = await deviceAPI.register({ device_name: name, platform });
    const { device_id, device_password } = response.data;

    localStorage.setItem('xdesk_device_id', device_id);
    localStorage.setItem('xdesk_device_password', device_password);

    set({ myDeviceId: device_id, myDevicePassword: device_password });
  },
}));
