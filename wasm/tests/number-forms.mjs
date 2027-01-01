// Given indexed number forms, the generated members must preserve values and reject lossy inputs.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, ActivityError } from '../js/activity.js';
const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/activity.wasm'));
assert.equal(typeof m.f64.margulesLnGammaRatio, 'function');
assert.throws(() => m.f64.margulesLnGammaRatio({ a12: 2n ** 53n + 1n, a21: 1n, x1: 0n }), ActivityError);
console.log('number forms: conversion edges pass');
