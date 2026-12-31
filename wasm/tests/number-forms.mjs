import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load, FluidNetworkError, STATUS } from '../js/fluid-network.js';
import { ratioInput } from '../js/number-inputs.js';
import { cases } from './number-form-cases.mjs';

const m = await load(await readFile(process.argv[2] ?? 'target/wasm/ricemath_fluid_network_wasm.wasm'));
const table = (await readFile('docs/number-forms.tsv', 'utf8')).trimEnd().split('\n');
const columns = table.shift().split('\t');
const rows = table.map(line => Object.fromEntries(line.split('\t').map((value, i) => [columns[i], value])));
const page = await readFile(new URL('../js/README.md', import.meta.url), 'utf8');

// An example's decimal spelling supplies the exact fraction, without a binary float intermediate.
const fraction = text => {
  const [mantissa, power = '0'] = text.toLowerCase().split('e');
  const digits = mantissa.split('.');
  const exponent = Number(power) - (digits[1]?.length ?? 0);
  const num = BigInt(digits.join(''));
  return exponent >= 0 ? { num: num * 10n ** BigInt(exponent), den: 1n }
    : { num, den: 10n ** BigInt(-exponent) };
};
const invalid = error => error instanceof FluidNetworkError &&
  error.status === STATUS.INVALID_INPUT && error.code === 'invalid_input' && error.input.length > 0;
const numericExample = text => text.split(',').every(arg => /^\s*-?[\d.e+_-]+(?:f64)?\s*$/i.test(arg));

test('given the number-form list when coverage runs then every form exists or has a specific omission', () => {
  assert.ok(cases.length >= 20, 'no generated scalar coverage');
  const seen = new Set();
  for (const row of rows) {
    const entry = cases.find(item => item.name === row.function);
    for (const [key, suffix] of [['f32', 'F32'], ['ratio', 'Ratio']]) {
      if (row[key] === '-') {
        if (entry) assert.equal(entry.forms.includes(key), false);
        continue;
      }
      if (entry) {
        assert.ok(entry.forms.includes(key));
        for (const api of [m.f64, m.f32]) assert.equal(typeof api[entry.member + suffix], 'function');
        assert.deepEqual(entry.example.map(Number), row.example.split(',').map(v => Number(v.trim().replace(/_f64|_/g, ''))));
        seen.add(entry.member + suffix);
      } else {
        assert.equal(numericExample(row.example), false, `scalar form missing: ${row.function}`);
        assert.match(page, new RegExp('`' + row.function + '` \\([^\\n]*' + key + '[^\\n]*\\): [^\\n]+'));
      }
    }
  }
  assert.deepEqual(Object.keys(m.f64).filter(name => /(?:F32|Ratio)$/.test(name)).sort(), [...seen].sort());
});

for (const entry of cases) {
  for (const form of entry.forms) {
    test(`given ${entry.name} ${form} example when called then it agrees with the plain function`, () => {
      const args = entry.example.map(Number);
      for (const api of [m.f64, m.f32]) {
        if (form === 'f32') {
          const result = api[entry.member + 'F32'](...args);
          assert.deepEqual(result, m.f32[entry.member](...args.map(Math.fround)));
          const values = typeof result === 'number' ? [result] : Object.values(result);
          for (const value of values) assert.equal(value, Math.fround(value));
          for (let index = 0; index < args.length; index += 1) {
            const bad = args.with(index, 2 ** 128);
            assert.throws(() => api[entry.member + 'F32'](...bad), invalid);
          }
        } else {
          const ratios = entry.example.map(fraction);
          const expected = m.f64[entry.member](...args);
          assert.deepEqual(api[entry.member + 'Ratio'](...ratios), expected);
          const mixed = ratios.map(v => v.num % v.den === 0n ? v.num / v.den : v);
          assert.deepEqual(api[entry.member + 'Ratio'](...mixed), expected);
          for (let index = 0; index < ratios.length; index += 1) {
            for (const bad of [9007199254740993n, { num: 9007199254740993n, den: 1n },
              { num: 1n, den: 0n }, 1n << 63n, -(1n << 63n) - 1n,
              { num: 1n << 63n, den: 2n }, { num: 1n, den: 1n << 63n }]) {
              assert.throws(() => api[entry.member + 'Ratio'](...ratios.with(index, bad)), invalid);
            }
          }
        }
      }
    });
  }
}

test('given ratio edge cases when converted then rounding is once with ties to even', () => {
  for (const [input, expected] of [
    [-(1n << 63n), -(2 ** 63)], [1n << 62n, 2 ** 62],
    [{ num: 1n, den: -3n }, -1 / 3], [{ num: 0n, den: -3n }, 0],
    [{ num: 9007199254740993n, den: 9007199254740992n }, 1],
    [{ num: 9007199254740995n, den: 9007199254740992n }, 1 + 2 ** -51],
    [{ num: 9223372036854775807n, den: 9223372036854775806n }, 1],
  ]) assert.equal(ratioInput(input, 'test'), expected);
  for (const bad of [1, null, {}, { num: 1n, den: 1 }, '1', { num: 1, den: 2n }]) {
    assert.throws(() => ratioInput(bad, 'test'), invalid);
  }
});

test('given invalid f32 inputs when called then they are errors with a named input', () => {
  for (const bad of [NaN, Infinity, -Infinity, 2 ** 128, -(2 ** 128), 1n, '1', null]) {
    assert.throws(() => m.f64.reynoldsF32(bad, 1, 1), invalid);
  }
});


test('given integer 2^53 + 1 when a rounded ratio form gets it then the result is an error', () => {
  for (const api of [m.f64, m.f32]) {
    assert.throws(() => api.reynoldsRatio(9007199254740993n, 1n, 1n), invalid);
  }
});
