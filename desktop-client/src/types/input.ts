export type InputEventType = 'mouse_move' | 'mouse_down' | 'mouse_up' | 'key_down' | 'key_up';

export interface InputEvent {
  type: InputEventType;
  x?: number;        // 归一化坐标 [0, 1]
  y?: number;        // 归一化坐标 [0, 1]
  button?: number;   // 0=左键, 1=中键, 2=右键
  key?: string;      // 键盘按键名称
  code?: string;     // 键盘按键代码
}
