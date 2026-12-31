// Checked input conversions shared by the generated number forms.
import { FluidNetworkError, STATUS } from './fluid-network.js';

/**
 * Report an input that cannot be carried by this number form.
 * @param {string} input
 * @param {string} reason
 * @returns {never}
 */
function invalid(input, reason) {
  throw new FluidNetworkError(STATUS.INVALID_INPUT, 'invalid_input', input, reason);
}

/**
 * Round a real input once, refusing overflow and non-number values.
 * @param {number} value
 * @param {string} input
 * @returns {number}
 */
export function singleInput(value, input) {
  if (typeof value !== 'number' || !Number.isFinite(Math.fround(value))) {
    return invalid(input, 'must be finite in f32');
  }
  return Math.fround(value);
}

/**
 * Check a signed 64-bit numerator or denominator before any reduction.
 * @param {unknown} value
 * @param {string} input
 * @returns {bigint}
 */
function integer(value, input) {
  if (typeof value !== 'bigint' || value < -(1n << 63n) || value >= (1n << 63n)) {
    return invalid(input, 'must be a signed 64-bit bigint');
  }
  return value;
}

/**
 * Convert a ratio to a real input. Large reduced parts must be exactly representable.
 * @param {import('./number-forms.js').RatioArg} value
 * @param {string} input
 * @returns {number}
 */
export function ratioInput(value, input) {
  if (typeof value !== 'bigint' && (value === null || typeof value !== 'object')) {
    return invalid(input, 'must be a bigint or a ratio');
  }
  let num = integer(typeof value === 'bigint' ? value : value.num, input);
  let den = integer(typeof value === 'bigint' ? 1n : value.den, input);
  if (den === 0n) return invalid(input, 'denominator must be nonzero');
  let a = num < 0n ? -num : num;
  let b = den < 0n ? -den : den;
  while (b !== 0n) [a, b] = [b, a % b];
  num /= a;
  den /= a;
  if (BigInt(Number(num)) !== num || BigInt(Number(den)) !== den) {
    return invalid(input, 'ratio parts cannot be represented exactly as numbers');
  }
  return Number(num) / Number(den);
}
