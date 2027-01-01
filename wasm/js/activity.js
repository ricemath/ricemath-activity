// JavaScript wrapper of the activity WebAssembly module (see docs/wasm.md).
// Every model result comes from the module.
import { FORMS } from './number-forms.js';

/** Error kinds of the C library, plus the wire error of the module. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  NO_VALUE: 2,
  NOT_CONVERGED: 3,
  NULL_POINTER: 4,
  PANIC: 5,
  UNKNOWN_ERROR: 6,
  BAD_CALL: 100,
});

/** Error of a module call. */
export class ActivityError extends Error {
  /**
   * @param {number} status C error code (kind in the low byte), or 100.
   * @param {string} code Kind name, for example `invalid_input`.
   * @param {string} input Name of the input in the detail record.
   * @param {string} reason Reason text of the detail record.
   */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ''}${reason ? `: ${reason}` : ''}`);
    this.name = 'ActivityError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/**
 * @typedef {{member: string, name: string, args: string[], results: string[]}} Entry
 * @typedef {ArrayLike<number> & Iterable<number>} NumberList
 * @typedef {Record<string, number | NumberList>} NamedArgs
 * @typedef {NumberList | NamedArgs | null | undefined} CallArgs
 * @typedef {Readonly<{value: number, stdDev: number, gradient: readonly number[]}>} Uncertain
 * @typedef {Readonly<Record<string, number | bigint | readonly number[] | readonly string[] | Readonly<Record<string, string>> | Uncertain | null | readonly (Uncertain | null)[]>>} Result
 * @typedef {(name: string, args?: CallArgs) => Result} Call
 * @typedef {(args: CallArgs) => Result} Method
 * @typedef {{call: Call, [member: string]: Call | Method}} Precision
 */

// Argument tokens: `name` is one slot, `name[]` is a length slot and its values,
// `name...` is the rest of the list. Results: `name` one slot, `name[]` the rest,
// `name#` an integer slot.
const I = 'n a[] b[] e[] f[]';
const G = 'n m r[] q[] main[] nu[] psiN a[] b[] e[] f[]';
const B = 'a12 a21 x1';
const SALT = 'a_phi beta0 beta1 c_phi alpha z_m z_x nu_m nu_x molality';
/** Member, function name, argument names, result fields. */
const TABLE = [
  ['margulesLnGamma', 'margules_ln_gamma', B, 'ln_gamma[]'],
  ['margulesGibbsExcess', 'margules_gibbs_excess', B, 'gibbs_excess'],
  ['vanLaarLnGamma', 'van_laar_ln_gamma', B, 'ln_gamma[]'],
  ['vanLaarGibbsExcess', 'van_laar_gibbs_excess', B, 'gibbs_excess'],
  ['wilsonLnGamma', 'wilson_ln_gamma', `${I} t x...`, 'ln_gamma[]'],
  ['wilsonGibbsExcess', 'wilson_gibbs_excess', `${I} t x...`, 'gibbs_excess'],
  ['nrtlLnGamma', 'nrtl_ln_gamma', `${I} alpha[] t x...`, 'ln_gamma[]'],
  ['nrtlGibbsExcess', 'nrtl_gibbs_excess', `${I} alpha[] t x...`, 'gibbs_excess'],
  ['uniquacLnGamma', 'uniquac_ln_gamma', `r[] q[] ${I} t x...`, 'ln_gamma[]'],
  ['uniquacGibbsExcess', 'uniquac_gibbs_excess', `r[] q[] ${I} t x...`, 'gibbs_excess'],
  ['regularLnGamma', 'regular_ln_gamma', 'v[] delta[] t x...', 'ln_gamma[]'],
  ['regularGibbsExcess', 'regular_gibbs_excess', 'v[] delta[] t x...', 'gibbs_excess'],
  ['regularFloryHugginsLnGamma', 'regular_flory_huggins_ln_gamma', 'v[] delta[] t x...', 'ln_gamma[]'],
  ['regularFloryHugginsGibbsExcess', 'regular_flory_huggins_gibbs_excess', 'v[] delta[] t x...', 'gibbs_excess'],
  ['unifacLnGamma', 'unifac_ln_gamma', `${G} t x...`, 'ln_gamma[]'],
  ['unifacGibbsExcess', 'unifac_gibbs_excess', `${G} t x...`, 'gibbs_excess'],
  ['unifacDortmundLnGamma', 'unifac_dortmund_ln_gamma', `${G} t x...`, 'ln_gamma[]'],
  ['unifacDortmundGibbsExcess', 'unifac_dortmund_gibbs_excess', `${G} t x...`, 'gibbs_excess'],
  ['unifacWorkLen', 'unifac_work_len', 'n g', 'work_len#'],
  ['margulesLnGammaDx', 'margules_ln_gamma_dx', B, 'derivatives[]'],
  ['margulesStability', 'margules_stability', B, 'stability'],
  ['vanLaarLnGammaDx', 'van_laar_ln_gamma_dx', B, 'derivatives[]'],
  ['vanLaarStability', 'van_laar_stability', B, 'stability'],
  ['nrtlLnGammaDn', 'nrtl_ln_gamma_dn', `${I} alpha[] t x...`, 'derivatives[]'],
  ['regularLnGammaDn', 'regular_ln_gamma_dn', 'v[] delta[] t x...', 'derivatives[]'],
  ['regularFloryHugginsLnGammaDn', 'regular_flory_huggins_ln_gamma_dn', 'v[] delta[] t x...', 'derivatives[]'],
  ['uniquacLnGammaDn', 'uniquac_ln_gamma_dn', `r[] q[] ${I} t x...`, 'derivatives[]'],
  ['bubblePressure', 'bubble_pressure', 'psat[] x[] slot', 'pressure y[]'],
  ['dewPressure', 'dew_pressure', 'psat[] y[] slot', 'pressure x[]'],
  ['dhllLnGamma', 'dhll_ln_gamma', 'a z_plus z_minus ionic_strength', 'ln_gamma'],
  ['edhLnGamma', 'edh_ln_gamma', 'a ba z_plus z_minus ionic_strength', 'ln_gamma'],
  ['daviesLnGamma', 'davies_ln_gamma', 'a z_plus z_minus ionic_strength', 'ln_gamma'],
  ['pitzerLnGamma', 'pitzer_ln_gamma', SALT, 'ln_gamma'],
  ['pitzerOsmoticCoefficient', 'pitzer_osmotic_coefficient', SALT, 'osmotic_coefficient'],
  ['wilsonLnGammaDt', 'wilson_ln_gamma_dt', `${I} t x...`, 'derivatives[]'],
  ['wilsonExcessEnthalpy', 'wilson_excess_enthalpy', `${I} t x...`, 'excess_enthalpy'],
  ['nrtlLnGammaDt', 'nrtl_ln_gamma_dt', `${I} alpha[] alpha_dt[] t x...`, 'derivatives[]'],
  ['nrtlExcessEnthalpy', 'nrtl_excess_enthalpy', `${I} alpha[] alpha_dt[] t x...`, 'excess_enthalpy'],
  ['uniquacLnGammaDt', 'uniquac_ln_gamma_dt', `r[] q[] ${I} t x...`, 'derivatives[]'],
  ['uniquacExcessEnthalpy', 'uniquac_excess_enthalpy', `r[] q[] ${I} t x...`, 'excess_enthalpy'],
  ['wilsonLnGammaDn', 'wilson_ln_gamma_dn', `${I} t x...`, 'derivatives[]'],
  ['unifacLnGammaDt', 'unifac_ln_gamma_dt', `${G} t x...`, 'derivatives[]'],
  ['unifacExcessEnthalpy', 'unifac_excess_enthalpy', `${G} t x...`, 'excess_enthalpy'],
  ['unifacLnGammaDn', 'unifac_ln_gamma_dn', `${G} t x...`, 'derivatives[]'],
  ['unifacDortmundLnGammaDt', 'unifac_dortmund_ln_gamma_dt', `${G} t x...`, 'derivatives[]'],
  ['unifacDortmundExcessEnthalpy', 'unifac_dortmund_excess_enthalpy', `${G} t x...`, 'excess_enthalpy'],
  ['unifacDortmundLnGammaDn', 'unifac_dortmund_ln_gamma_dn', `${G} t x...`, 'derivatives[]'],
].map(([member, name, args, results]) => ({
  member,
  name,
  args: args.split(' '),
  results: results.split(' '),
}));


/** Members that accept a record `{ value, stdDev }` for a real input. */
const UNCERTAIN_MEMBERS = new Set([
  'margules_ln_gamma', 'margules_gibbs_excess', 'van_laar_ln_gamma', 'van_laar_gibbs_excess',
  'margules_ln_gamma_dx', 'margules_stability', 'van_laar_ln_gamma_dx', 'van_laar_stability',
  'dhll_ln_gamma', 'edh_ln_gamma', 'davies_ln_gamma', 'pitzer_ln_gamma', 'pitzer_osmotic_coefficient',
]);
/** Whole-number inputs: charges and counts are exact. */
const isCount = (/** @type {string} */ key) => /^(z_|nu_)/.test(key);
/** @param {unknown} v */
const isRecord = (v) => typeof v === 'object' && v !== null && !Array.isArray(v) && !ArrayBuffer.isView(v)
  && typeof (/** @type {any} */ (v)).value === 'number' && 'stdDev' in v;
/** An `Uncertain` object of the uncertain library: its correlations would be lost. @param {unknown} v */
const isUncertainObject = (v) => typeof v === 'object' && v !== null && !Array.isArray(v) && !isRecord(v)
  && (/** @type {any} */ (v)).constructor?.name === 'Uncertain';

const DETAIL_SIZE = 208;
const TWO53 = 2 ** 53;

/** File name of the module packaged next to this file (see wasm/build-npm.sh). */
const PACKAGED_WASM = 'activity.wasm';

/**
 * Read the bytes of the packaged module: node:fs in Node, fetch in a browser.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(PACKAGED_WASM, import.meta.url);
  /** @type {{process?: {versions?: {node?: string}}}} */
  const host = /** @type {any} */ (globalThis);
  if (url.protocol === 'file:' && host.process?.versions?.node) {
    // Specifiers in variables: the wrapper type-checks without Node types.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const fs = await import(fsName);
    const nodeUrl = await import(urlName);
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Load the module and return the five members.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 *   Module or its bytes; without it, the .wasm file packaged next to this file.
 * @param {Array<(composition: number[]) => ArrayLike<number>>} [callbacks]
 *   Host callbacks by slot: composition in, ln_gamma out.
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: readonly string[], f64: object, f32: object}>}
 */
export async function load(source, callbacks = []) {
  if (source === undefined) source = await packagedBytes();
  /** @type {WebAssembly.Memory} */
  let memory;
  const env = {
    /** @param {number} slot @param {number} address */
    rm_activity_host_call(slot, address) {
      try {
        const host = callbacks[slot];
        if (!host || !memory) return 1;
        const view = new Float64Array(memory.buffer);
        const base = address / 8;
        const n = view[base];
        const out = host(Array.from(view.subarray(base + 1, base + 1 + n)));
        if (!out || out.length < n) return 1;
        for (let i = 0; i < n; i += 1) view[base + 1 + n + i] = out[i];
        return 0;
      } catch {
        return 1;
      }
    },
  };
  const instance = source instanceof WebAssembly.Module
    ? await WebAssembly.instantiate(source, { env })
    : (await WebAssembly.instantiate(/** @type {BufferSource} */ (source), { env })).instance;
  const x = instance.exports;
  // The module exports its linear memory and numeric wire functions.
  memory = /** @type {WebAssembly.Memory} */ (x.memory);
  /** @param {string} name */
  const e = (name) => /** @type {(...args: number[]) => number} */ (x[`rm_activity_wasm_${name}`]);
  /** @param {number} address */
  const text = (address) => {
    const bytes = new Uint8Array(memory.buffer);
    let end = address;
    while (bytes[end] !== 0) end += 1;
    return new TextDecoder().decode(bytes.subarray(address, end));
  };
  const count = e('function_count')();
  const functionNames = Object.freeze(
    Array.from({ length: count }, (_, i) => text(e('function_name')(i))),
  );

  /** @param {number} status */
  const fail = (status) => {
    let input = '';
    let reason = '';
    if (status !== STATUS.BAD_CALL) {
      const at = e('error_ptr')();
      const bytes = new Uint8Array(memory.buffer, at, DETAIL_SIZE);
      /** @param {number} from @param {number} size */
      const field = (from, size) => {
        const part = bytes.subarray(from, from + size);
        const end = part.indexOf(0);
        return new TextDecoder().decode(end < 0 ? part : part.subarray(0, end));
      };
      input = field(48, 32);
      reason = field(80, 128);
    }
    return new ActivityError(status, text(e('status_name')(status)), input, reason);
  };

  /**
   * Flatten named arguments to wire slots.
   * @param {Entry} entry
   * @param {NamedArgs} args
   */
  const flatten = (entry, args) => {
    const slots = [];
    /** @param {string} why */
    const bad = (why) => new ActivityError(STATUS.BAD_CALL, 'bad_call', '', why);
    for (const token of entry.args) {
      const key = token.replace(/(\[\]|\.\.\.)$/, '');
      const value = args[key];
      if (token.endsWith('[]')) {
        if (!Array.isArray(value) && !ArrayBuffer.isView(value)) throw bad(`${key} must be a list`);
        slots.push(/** @type {NumberList} */ (value).length, .../** @type {NumberList} */ (value));
      } else if (token.endsWith('...')) {
        if (!Array.isArray(value) && !ArrayBuffer.isView(value)) throw bad(`${key} must be a list`);
        slots.push(.../** @type {NumberList} */ (value));
      } else {
        if (typeof value !== 'number') throw bad(`${key} must be a number`);
        slots.push(value);
      }
    }
    return slots;
  };

  /**
   * @param {Entry} entry
   * @param {number[]} values
   * @param {(index: number) => bigint} bits
   */
  const decode = (entry, values, bits) => {
    /** @type {Record<string, number | bigint | readonly number[]>} */
    const result = {};
    let at = 0;
    for (const token of entry.results) {
      if (token.endsWith('[]')) {
        result[token.slice(0, -2)] = Object.freeze(values.slice(at));
        at = values.length;
      } else if (token.endsWith('#')) {
        const v = values[at];
        result[token.slice(0, -1)] = Number.isInteger(v) && v >= 1 && v <= TWO53 ? v : bits(at);
        at += 1;
      } else {
        result[token] = values[at];
        at += 1;
      }
    }
    return Object.freeze(result);
  };

  /** @param {string} callName */
  const precision = (callName) => {

  /**
   * Call with records `{ value, stdDev }`; the inputs count as independent.
   * @param {Entry} entry
   * @param {number} number
   * @param {Record<string, any>} args
   */
  const runUncertain = (entry, number, args) => {
    /** @param {string} why */
    const bad = (why) => new ActivityError(STATUS.BAD_CALL, 'bad_call', '', why);
    if (!UNCERTAIN_MEMBERS.has(entry.name)) throw bad(`${entry.name} does not take an uncertain number`);
    const slots = [];
    for (const key of entry.args) {
      const v = args[key];
      if (isUncertainObject(v)) {
        throw bad(`${key}: an Uncertain object cannot be used here because its correlations would be lost; give { value, stdDev } and the correlation is not used`);
      }
      if (isCount(key)) {
        if (typeof v !== 'number') throw bad(`${key} must be a plain number (exact)`);
        slots.push(v);
      } else if (typeof v === 'number') {
        slots.push(v, 0);
      } else if (isRecord(v)) {
        slots.push(v.value, v.stdDev);
      } else {
        throw bad(`${key} must be a number or { value, stdDev }`);
      }
    }
    const at = e('u_args')(slots.length);
    if (at === 0 && slots.length > 0) throw fail(STATUS.BAD_CALL);
    new Float64Array(memory.buffer, at, slots.length).set(slots);
    const status = e('u_call')(number, callName === 'call_f32' ? 1 : 0);
    const textAt = e('u_text_ptr')();
    const bytes = new Uint8Array(memory.buffer, textAt, e('u_text_len')());
    const texts = new TextDecoder().decode(bytes).split('\0');
    texts.pop();
    if (status !== 0) {
      if (status === STATUS.BAD_CALL) throw fail(status);
      const named = e('u_status_name')(status);
      const code = named ? text(named) : text(e('status_name')(status));
      throw new ActivityError(status, code, '', texts[0] ?? '');
    }
    const all = Array.from(new Float64Array(memory.buffer, e('u_result_ptr')(), e('u_result_len')()));
    const width = all.length / texts.length;
    const warnings = [];
    /** @type {Record<string, string>} */
    const unavailable = {};
    const outputs = [];
    const base = entry.results[0].replace(/\[\]$/, '');
    for (let i = 0; i < texts.length; i += 1) {
      const row = all.slice(i * width, (i + 1) * width);
      const key = texts.length > 1 ? `${base}[${i}]` : base;
      if (row[0] === 2) {
        unavailable[key] = texts[i];
        outputs.push(null);
      } else {
        if (row[0] === 1) {
          const message = `near_limit: ${texts[i]} is within 2 standard deviations of its limit`;
          warnings.push(message);
          console.warn(message);
        }
        outputs.push(Object.freeze({ value: row[1], stdDev: row[2], gradient: Object.freeze(row.slice(3)) }));
      }
    }
    return Object.freeze({
      [base]: texts.length > 1 ? Object.freeze(outputs) : outputs[0],
      warnings: Object.freeze(warnings),
      unavailable: Object.freeze(unavailable),
    });
  };
    /** @type {Call} */
    const run = (name, args) => {
      const number = functionNames.indexOf(name);
      const entry = TABLE.find((t) => t.name === name);
      if (number < 0 || !entry) throw new ActivityError(STATUS.BAD_CALL, 'bad_call', '', `unknown function ${name}`);
      // A record is looked for only when the plain path finds an argument that is not a number.
      if (args && !Array.isArray(args) && !ArrayBuffer.isView(args)
        && Object.values(args).some((v) => typeof v === 'object' && !Array.isArray(v) && !ArrayBuffer.isView(v))) {
        return runUncertain(entry, number, /** @type {NamedArgs} */ (args));
      }
      const slots = Array.isArray(args) || ArrayBuffer.isView(args) ? Array.from(/** @type {NumberList} */ (args)) : flatten(entry, /** @type {NamedArgs} */ (args ?? {}));
      const at = e('args')(slots.length);
      if (at === 0 && slots.length > 0) throw fail(STATUS.BAD_CALL);
      new Float64Array(memory.buffer, at, slots.length).set(slots);
      const status = e(callName)(number);
      if (status !== 0) throw fail(status);
      const ptr = e('result_ptr')();
      const length = e('result_len')();
      const values = Array.from(new Float64Array(memory.buffer, ptr, length));
      /** @param {number} i */
      const bits = (i) => new BigUint64Array(memory.buffer.slice(ptr, ptr + length * 8))[i];
      return decode(entry, values, bits);
    };
    /** @type {Precision} */
    const api = { call: run };
    for (const entry of TABLE) api[entry.member] = (/** @type {CallArgs} */ args) => run(entry.name, args);
    return api;
  };

  /** Forward signed integer pairs without passing through a JavaScript number.
   * @param {number} index @param {boolean} exact @param {string[]} keys
   * @param {any} args @param {boolean} integerOnly
   * @returns {any}
   */
  const ratioCall = (index, exact, keys, args, integerOnly) => {
    const pairs = keys.map((key) => {
      let value = args?.[key];
      if (isCount(key) && typeof value === 'number' && Number.isSafeInteger(value)) value = BigInt(value);
      if (typeof value === 'bigint') value = { num: value, den: 1n };
      else if (integerOnly) throw new ActivityError(STATUS.INVALID_INPUT, 'invalid_input', key, 'bigint required');
      for (const part of ['num', 'den']) {
        const v = value?.[part];
        if (typeof v !== 'bigint' || v < -(1n << 63n) || v >= (1n << 63n)) {
          throw new ActivityError(STATUS.INVALID_INPUT, 'invalid_input', key, 'signed 64-bit bigint required');
        }
      }
      return value;
    });
    const at = e('ratio_args')();
    const view = new DataView(memory.buffer);
    pairs.forEach((value, i) => {
      view.setBigInt64(at + i * 16, value.num, true);
      view.setBigInt64(at + i * 16 + 8, value.den, true);
    });
    const status = e('ratio_call')(index);
    if (status !== 0) throw fail(status);
    const ptr = e('ratio_result')(exact ? 1 : 0);
    const result = new DataView(memory.buffer);
    const entry = TABLE.find((t) => t.member === FORMS.find((f) => f[3] === index)?.[1]);
    if (!entry) throw fail(STATUS.BAD_CALL);
    const key = entry.results[0].replace(/\[\]$/, '');
    const value = exact
      ? Object.freeze({ num: result.getBigInt64(ptr, true), den: result.getBigInt64(ptr + 8, true) })
      : entry.results[0].endsWith('[]')
        ? Object.freeze([result.getFloat64(ptr, true), result.getFloat64(ptr + 8, true)])
        : result.getFloat64(ptr, true);
    return Object.freeze({ [key]: value });
  };

  /** @param {any} args @returns {any} */
  const roundInputs = (args) => {
    if (Array.isArray(args) || ArrayBuffer.isView(args)) return Array.from(/** @type {NumberList} */ (args), Math.fround);
    return Object.fromEntries(Object.entries(args ?? {}).map(([key, value]) => [key,
      /^(n|m|psiN|slot|main)$/.test(key) || isCount(key) ? value
        : typeof value === 'number' ? Math.fround(value)
          : Array.from(/** @type {NumberList} */ (value), Math.fround),
    ]));
  };

  const f64 = precision('call');
  const f32 = precision('call_f32');
  for (const api of [f64, f32]) {
    for (const [member, base, form, index, exact, keys] of FORMS) {
      api[member] = form === 'f32'
        ? (args) => f32[base](roundInputs(args))
        : (args) => ratioCall(index, exact, keys, args, form === 'i64');
    }
    Object.freeze(api);
  }
  return Object.freeze({
    version: text(e('version')()),
    exports: x,
    functionNames,
    f64,
    f32,
  });
}
