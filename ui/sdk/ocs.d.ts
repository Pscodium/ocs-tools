// Tipos do @ocs/sdk (ver ocs.js e docs/plugins.md).
export declare const apiVersion: 1;
export declare const command: string | null;
export declare const clipboard: {
  writeText(text: string): Promise<void>;
  readText(): Promise<string | null>;
  writeImage(image: { width: number; height: number; data: Uint8ClampedArray | Uint8Array }): Promise<void>;
};
export declare const fs: {
  save(name: string, data: Blob | ArrayBuffer | Uint8Array | string): Promise<string | null>;
};
export declare const storage: {
  get<T = unknown>(key: string): Promise<T | null>;
  set(key: string, value: unknown): Promise<void>;
  remove(key: string): Promise<void>;
};
export interface Frame {
  width: number;
  height: number;
  data: Uint8ClampedArray;
}
export declare const screen: { frame(): Promise<Frame> };
export declare const shell: { open(url: string): Promise<void> };
/** QR em SVG; rejeita texto vazio ou acima de 2953 bytes. */
export declare const qr: { svg(text: string): Promise<string> };
export declare const win: {
  close(): Promise<void>;
  show(): Promise<void>;
  setSize(width: number, height: number): Promise<void>;
  startDragging(): Promise<void>;
  setAlwaysOnTop(value: boolean): Promise<void>;
};
export declare function done(): Promise<void>;
declare const ocs: {
  apiVersion: 1;
  command: string | null;
  clipboard: typeof clipboard;
  storage: typeof storage;
  screen: typeof screen;
  shell: typeof shell;
  fs: typeof fs;
  qr: typeof qr;
  window: typeof win;
  done: typeof done;
};
export default ocs;
