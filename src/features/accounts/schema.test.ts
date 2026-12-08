import { describe, expect, it } from 'vitest';
import { createAccountSchema } from './schema';

describe('createAccountSchema', () => {
  it('normalizes valid 3-letter currency and accepts valid payload', () => {
    const parsed = createAccountSchema.parse({
      name: '招商银行',
      kind: 'asset',
      subtype: 'bank',
      currency: 'cny',
      openingBalanceText: '1000.00',
      occurredOn: '2026-12-08',
    });
    expect(parsed.currency).toBe('CNY');
  });

  it('rejects empty name and invalid currency code', () => {
    const res = createAccountSchema.safeParse({
      name: '   ',
      kind: 'asset',
      subtype: 'bank',
      currency: 'CN',
      openingBalanceText: '0',
      occurredOn: '2026-12-08',
    });
    expect(res.success).toBe(false);
  });
});
