import assert from 'node:assert/strict';
import test from 'node:test';
import {setImmediate} from 'node:timers/promises';
import {manageSubscriptions} from '../src/event-subscriptions.ts';

test('partial registration failure releases both early and late listeners', async () => {
  const late = Promise.withResolvers();
  const calls = [];
  const dispose = manageSubscriptions([
    Promise.resolve(() => calls.push('early')),
    Promise.reject(new Error('registration failed')),
    late.promise,
  ], () => calls.push('ready'), error => calls.push(error.message));
  await setImmediate();
  late.resolve(() => calls.push('late'));
  await setImmediate();
  dispose();
  assert.deepEqual(calls, ['early', 'registration failed', 'late']);
});

test('unmount during registration releases the listener without starting a refresh', async () => {
  const late = Promise.withResolvers();
  const calls = [];
  const dispose = manageSubscriptions([late.promise], () => calls.push('ready'), assert.fail);
  dispose();
  late.resolve(() => calls.push('stopped'));
  await setImmediate();
  assert.deepEqual(calls, ['stopped']);
});
