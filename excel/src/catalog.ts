// The list of Excel functions. functions.json and the manifest are generated from it (tools/gen_excel.mjs).

export interface Param {
  name: string;
  description: string;
  type: 'string' | 'number' | 'any';
  dimensionality: 'scalar' | 'matrix';
  optional?: boolean;
}

export interface Entry {
  /** Excel name, in the namespace RICEMATH.FORTRANIO. */
  id: string;
  /** Name of the function of the wasm package that this function calls. */
  wasm: string;
  description: string;
  params: Param[];
  result: 'scalar' | 'matrix';
}

const text = (name: string, description: string): Param => ({ name, description, type: 'string', dimensionality: 'scalar' });
const num = (name: string, description: string, optional = false): Param =>
  ({ name, description, type: 'number', dimensionality: 'scalar', ...(optional ? { optional: true } : {}) });
const blanks: Param = { name: 'blanks', description: 'How blanks inside the field are read: "null" (BN, default) or "zero" (BZ).', type: 'string', dimensionality: 'scalar', optional: true };

export const catalog: Entry[] = [
  { id: 'READREAL', wasm: 'parseRealFree', description: 'Reads a Fortran real number from text (1.5, 1D3, 1.5+3, inf).', params: [text('text', 'The text of the number.')], result: 'scalar' },
  { id: 'READREAL32', wasm: 'parseRealFreeF32', description: 'Like READREAL, rounded once to single precision.', params: [text('text', 'The text of the number.')], result: 'scalar' },
  { id: 'READREALFIELD', wasm: 'parseRealField', description: 'Reads a real number from a field of width w with d decimals (Fw.d).', params: [text('text', 'The text of the field.'), num('w', 'Width of the field.'), num('d', 'Number of decimals when the text has no point.'), num('scale', 'Scale factor (nP), default 0.', true), blanks], result: 'scalar' },
  { id: 'READREALFIELD32', wasm: 'parseRealFieldF32', description: 'Like READREALFIELD, rounded once to single precision.', params: [text('text', 'The text of the field.'), num('w', 'Width of the field.'), num('d', 'Number of decimals when the text has no point.'), num('scale', 'Scale factor (nP), default 0.', true), blanks], result: 'scalar' },
  { id: 'READINT', wasm: 'parseIntField', description: 'Reads an integer from a field of width w (Iw).', params: [text('text', 'The text of the field.'), num('w', 'Width of the field.'), blanks], result: 'scalar' },
  { id: 'READRADIX', wasm: 'parseRadixField', description: 'Reads an unsigned integer in radix 2, 8 or 16 from a field of width w (Bw, Ow, Zw).', params: [text('text', 'The text of the field.'), num('w', 'Width of the field.'), num('radix', 'Radix: 2, 8 or 16.'), blanks], result: 'scalar' },
  { id: 'READLOGICAL', wasm: 'parseLogicalField', description: 'Reads a logical value from a field of width w (Lw).', params: [text('text', 'The text of the field.'), num('w', 'Width of the field.')], result: 'scalar' },
  { id: 'DIGITSFIXED', wasm: 'digitsFixed', description: 'Gives the exact digits of x with d decimals, as text (a tie goes to the even digit).', params: [num('x', 'The number.'), num('d', 'Number of decimals.')], result: 'scalar' },
  { id: 'DIGITSEXP', wasm: 'digitsExp', description: 'Gives n significant digits of x and the decimal exponent, as one row: digits, exponent.', params: [num('x', 'The number.'), num('n', 'Number of significant digits.')], result: 'matrix' },
  { id: 'EXPANDTABS', wasm: 'expandTabs', description: 'Replaces each tab of a source line by blanks up to the next multiple of 8 columns.', params: [text('line', 'The line of source text.')], result: 'scalar' },
  { id: 'TRIMTEXT', wasm: 'trim', description: 'Removes the blanks at the end of the text.', params: [text('text', 'The text.')], result: 'scalar' },
  { id: 'FORMATWRITE', wasm: 'formatWrite', description: 'Writes values with a Fortran FORMAT. Gives one row for each record, in one column.', params: [text('format', 'The FORMAT, for example "(I5,F8.2)".'), { name: 'values', description: 'The values, in one row or one column.', type: 'any', dimensionality: 'matrix' }, { name: 'types', description: 'The type of each value: i4, i8, r4, r8, l or aN (for example a5).', type: 'string', dimensionality: 'matrix' }], result: 'matrix' },
  { id: 'FORMATREAD', wasm: 'formatRead', description: 'Reads one record with a Fortran FORMAT. Gives one row with one cell for each value.', params: [text('format', 'The FORMAT, for example "(I3,A3,L2)".'), text('record', 'The text of the record.'), { name: 'types', description: 'The type of each value: i4, i8, r4, r8, l or aN, in one row or one column.', type: 'string', dimensionality: 'matrix' }], result: 'matrix' },
  { id: 'FIXEDCOLUMNS', wasm: 'formatRead', description: 'Cuts one record into fixed columns of the given widths. Gives one row of text.', params: [text('record', 'The text of the record.'), { name: 'widths', description: 'The width of each column, in one row or one column.', type: 'number', dimensionality: 'matrix' }], result: 'matrix' },
];

/** Functions of the wasm package that Excel cannot call, with the reason (also written on the page). */
export const notForExcel: Record<string, string> = {
  load: 'it loads the WebAssembly file; the add-in calls init once at start.',
  init: 'it loads the WebAssembly file; the add-in calls it once at start.',
  heldBytes: 'it is a memory check for programs.',
  FortranioError: 'it is the error class; Excel shows #VALUE! or #NUM! instead.',
};
