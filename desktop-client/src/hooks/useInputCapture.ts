import { useEffect, RefObject } from 'react';
import { InputEvent } from '../types/input';

interface UseInputCaptureOptions {
  videoRef: RefObject<HTMLVideoElement>;
  enabled: boolean;
  onInputEvent: (event: InputEvent) => void;
}

export function useInputCapture({ videoRef, enabled, onInputEvent }: UseInputCaptureOptions) {
  useEffect(() => {
    const video = videoRef.current;
    if (!video || !enabled) return;

    // 鼠标移动
    const handleMouseMove = (e: MouseEvent) => {
      const rect = video.getBoundingClientRect();
      const x = (e.clientX - rect.left) / rect.width;
      const y = (e.clientY - rect.top) / rect.height;
      onInputEvent({ type: 'mouse_move', x, y });
    };

    // 鼠标按下
    const handleMouseDown = (e: MouseEvent) => {
      e.preventDefault();
      const rect = video.getBoundingClientRect();
      const x = (e.clientX - rect.left) / rect.width;
      const y = (e.clientY - rect.top) / rect.height;
      onInputEvent({ type: 'mouse_down', x, y, button: e.button });
    };

    // 鼠标释放
    const handleMouseUp = (e: MouseEvent) => {
      e.preventDefault();
      const rect = video.getBoundingClientRect();
      const x = (e.clientX - rect.left) / rect.width;
      const y = (e.clientY - rect.top) / rect.height;
      onInputEvent({ type: 'mouse_up', x, y, button: e.button });
    };

    // 键盘按下
    const handleKeyDown = (e: KeyboardEvent) => {
      e.preventDefault();
      onInputEvent({ type: 'key_down', key: e.key, code: e.code });
    };

    // 键盘释放
    const handleKeyUp = (e: KeyboardEvent) => {
      e.preventDefault();
      onInputEvent({ type: 'key_up', key: e.key, code: e.code });
    };

    // 绑定事件
    video.addEventListener('mousemove', handleMouseMove);
    video.addEventListener('mousedown', handleMouseDown);
    video.addEventListener('mouseup', handleMouseUp);
    window.addEventListener('keydown', handleKeyDown);
    window.addEventListener('keyup', handleKeyUp);

    // 阻止右键菜单
    const handleContextMenu = (e: Event) => e.preventDefault();
    video.addEventListener('contextmenu', handleContextMenu);

    return () => {
      video.removeEventListener('mousemove', handleMouseMove);
      video.removeEventListener('mousedown', handleMouseDown);
      video.removeEventListener('mouseup', handleMouseUp);
      window.removeEventListener('keydown', handleKeyDown);
      window.removeEventListener('keyup', handleKeyUp);
      video.removeEventListener('contextmenu', handleContextMenu);
    };
  }, [videoRef, enabled, onInputEvent]);
}
