import { invoke } from '@tauri-apps/api/core';

export type IpcErrorCode = 'invalid_input' | 'unsupported' | 'permission_denied' | 'storage' | 'cancelled' | 'internal';
export interface IpcError {
  code: IpcErrorCode;
  message_key: string;
  retryable: boolean;
  capability?: string;
}
export type ResultStatus = 'complete' | 'partial' | 'cancelled' | 'failed';
export interface ResultEnvelope<T> {
  schema_version: number;
  request_id: string;
  status: ResultStatus;
  data: T | null;
  errors: IpcError[];
}
export interface AppMetadata { name: string; version: string }

export function getAppMetadata() {
  return invoke<ResultEnvelope<AppMetadata>>('app_metadata');
}

export function setLocale(locale: 'en' | 'es') {
  return invoke<ResultEnvelope<null>>('set_locale', { locale });
}
