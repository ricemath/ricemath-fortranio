import { FortranioError } from './engine.ts';

/** The error of an Excel function: `code` is `#VALUE!` or `#NUM!`; the message names the argument. */
export class ExcelError extends Error {
  readonly code: '#VALUE!' | '#NUM!';
  constructor(code: '#VALUE!' | '#NUM!', message: string) {
    super(message);
    this.name = 'ExcelError';
    this.code = code;
  }
}

/** Makes the error that Excel shows. In Excel the runtime class is used; in Node the class above. */
export function excelError(code: '#VALUE!' | '#NUM!', message: string): Error {
  const rt = typeof CustomFunctions === 'undefined' ? undefined : CustomFunctions;
  if (rt) return new rt.Error(code === '#NUM!' ? rt.ErrorCode.invalidNumber : rt.ErrorCode.invalidValue, message);
  return new ExcelError(code, message);
}

/** Maps any error to `#VALUE!` or `#NUM!`. A number that does not fit gives `#NUM!`; all else gives `#VALUE!`. */
export function toExcelError(e: unknown): Error {
  if (e instanceof FortranioError) {
    const num = e.kind === 'overflow' || e.kind === 'limit';
    return excelError(num ? '#NUM!' : '#VALUE!', `${e.argument}: ${e.kind}: ${e.reason}`);
  }
  if (e instanceof ExcelError) return e;
  return excelError('#VALUE!', e instanceof Error ? e.message : String(e));
}

/** Gives an error for a bad argument of an Excel function. */
export function argError(argument: string, reason: string, code: '#VALUE!' | '#NUM!' = '#VALUE!'): Error {
  return excelError(code, `${argument}: ${reason}`);
}
