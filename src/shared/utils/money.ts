const ZERO_DECIMAL_CURRENCIES = new Set(['JPY', 'KRW']);

export function getCurrencyFractionDigits(currency: string): number {
  return ZERO_DECIMAL_CURRENCIES.has(currency.toUpperCase()) ? 0 : 2;
}

/**
 * Format signed integer minor units into a display string without floating-point arithmetic.
 */
export function formatMinorToDisplay(amountMinor: number, currency: string): string {
  const digits = getCurrencyFractionDigits(currency);
  const negative = amountMinor < 0;
  const absVal = Math.abs(Math.trunc(amountMinor));

  if (digits === 0) {
    const formatted = absVal.toLocaleString('en-US');
    return `${negative ? '-' : ''}${formatted} ${currency.toUpperCase()}`;
  }

  const scale = 100;
  const whole = Math.floor(absVal / scale);
  const frac = absVal % scale;
  const wholeStr = whole.toLocaleString('en-US');
  const fracStr = String(frac).padStart(2, '0');
  return `${negative ? '-' : ''}${wholeStr}.${fracStr} ${currency.toUpperCase()}`;
}

/**
 * Parse a decimal string (e.g. "1000.50" or "-25.5") into signed integer minor units
 * using string splitting rather than float multiplication.
 */
export function parseDecimalToMinor(raw: string, currency: string): number {
  const trimmed = raw.trim();
  if (!trimmed) {
    throw new Error('金额不能为空');
  }
  const match = /^([+-])?(\d+)(?:\.(\d+))?$/.exec(trimmed);
  if (!match) {
    throw new Error('请输入有效的数字金额');
  }

  const sign = match[1] === '-' ? -1 : 1;
  const intPart = match[2] ?? '0';
  const fracPart = match[3] ?? '';
  const digits = getCurrencyFractionDigits(currency);

  if (digits === 0) {
    if (fracPart.length > 0 && Number(fracPart) !== 0) {
      throw new Error(`${currency.toUpperCase()} 不支持小数位`);
    }
    const minor = sign * Number.parseInt(intPart, 10);
    if (!Number.isSafeInteger(minor)) {
      throw new Error('金额超出安全整数范围');
    }
    return minor;
  }

  if (fracPart.length > digits) {
    throw new Error(`${currency.toUpperCase()} 最多支持 ${digits} 位小数`);
  }

  const paddedFrac = fracPart.padEnd(digits, '0');
  const combined = `${intPart}${paddedFrac}`;
  const minor = sign * Number.parseInt(combined, 10);
  if (!Number.isSafeInteger(minor)) {
    throw new Error('金额超出安全整数范围');
  }
  return minor;
}
