import { readFile } from 'node:fs/promises';
import { load, FluidNetworkError } from './fluid-network.js';

const m = await load(await readFile(process.argv[2]));
console.log('hazenWilliamsLoss:', JSON.stringify(m.f64.hazenWilliamsLoss(0.1, 1000, 0.3, 130)));
console.log('reynolds:', m.f64.reynolds(0.1, 0.2, 0.000001));
console.log('emitterFlow:', JSON.stringify(m.f64.emitterFlow(0.5, 0.5, 20)));
console.log('pumpCurveOnePoint:', JSON.stringify(m.f64.pumpCurveOnePoint(0.1, 50)));
console.log('reynolds f32:', m.f32.reynolds(0.1, 0.2, 0.000001));
try {
  m.f64.reynolds(0.1, 0, 0.000001);
  throw new Error('Expected an invalid diameter error');
} catch (e) {
  if (!(e instanceof FluidNetworkError)) throw e;
  console.log(`error: status ${e.status} code ${e.code} input ${e.input} reason ${e.reason}`);
}
