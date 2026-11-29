import { describe, expect, it } from 'vitest';
import { cn } from './utils';

describe('cn', () => {
  it('joins classes and skips false conditions', () => {
    expect(cn('button', false && 'hidden', 'p-4')).toBe('button p-4');
  });
});
