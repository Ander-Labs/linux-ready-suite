import { clsx, type ClassValue } from 'clsx';

export type { ClassValue };
export type WithElementRef<T> = T & { ref?: HTMLElement | null };

export function cn(...inputs: ClassValue[]) {
  return clsx(inputs);
}
