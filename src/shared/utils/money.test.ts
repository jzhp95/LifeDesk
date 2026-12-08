import { describe, expect, it } from 'vitest';
import { formatMinorToDisplay, parseDecimalToMinor } from './money';

describe('money utilities', () => {
  it('formats signed integer minor units without floating-point drift', () => {
    expect(formatMinorToDisplay(100000, 'CNY')).toBe('1,000.00 CNY');
    expect(formatMinorToDisplay(-2505, 'USD')).toBe('-25.05 USD');
    expect(formatMinorToDisplay(1500, 'JPY')).toBe('1,500 JPY');
  });

  it('parses decimal strings to exact minor units', () => {
    expect(parseDecimalToMinor('1000.50', 'CNY')).toBe(100050);
    expect(parseDecimalToMinor('0', 'CNY')).toBe(0);
    expect(parseDecimalToMinor('-12.3', 'CNY')).toBe(-1230);
    expect(parseDecimalToMinor('500', 'JPY')).toBe(500);
  });

  it('rejects excess fractional digits or invalid input', () => {
    expect(() => parseDecimalToMinor('1.234', 'CNY')).toThrow();
    expect(() => parseDecimalToMinor('1.5', 'JPY')).toThrow();
    expect(() => parseDecimalToMinor('abc', 'CNY')).toThrow();
  });
});
