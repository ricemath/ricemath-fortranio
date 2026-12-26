"""Write the .m files of matlab/+ricemath/+fortranio/ and matlab/README.md.

Run `python3 -I tools/gen_matlab.py` to write them, and `python3 -I tools/gen_matlab.py --check` to fail when a
committed file differs. The gateway matlab/src/ricemath_fortranio_mex.c is hand written; each .m file calls it.
"""
import importlib.util
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PKG = ROOT / "matlab" / "+ricemath" / "+fortranio"
KINDS = "'int4', 'int8', 'real4', 'real8', 'complex4', 'complex8', 'logical' or 'text:W'"

# name, one line, [(input, plain words with unit)], outputs, errors, example lines, example result, body
F = []


def add(name, line, inputs, outputs, example, result, body, errors=None):
    F.append({"name": name, "line": line, "inputs": inputs, "outputs": outputs, "example": example, "result": result,
              "body": body, "errors": errors or "ricemath:fortranio:invalid_input when the text is not valid for the field; "
                  "the message has the argument name and the position of the first bad character."})


T = "text (character row or cell array of them; no unit)"
add("parse_real_free", "Read a real number in list-directed form, as a double.",
    [("text", T)], "x: double, same size as text.",
    "x = ricemath.fortranio.parse_real_free('1.5-3')", "x = 1.5000e-03",
    "x = ricemath.fortranio.internal.each('parse_real_free', 'double', text, 'text');")
add("parse_real_free_f32", "Read a real number in list-directed form, as a single.",
    [("text", T)], "x: single, same size as text.",
    "x = ricemath.fortranio.parse_real_free_f32('0.1')", "x = 0.1000",
    "x = ricemath.fortranio.internal.each('parse_real_free_f32', 'single', text, 'text');")
for suffix, cls in (("", "double"), ("_f32", "single")):
    add("parse_real_field" + suffix, f"Read an Fw.d field as a {cls}.",
        [("text", T), ("w", "field width in characters"), ("d", "digits after the point when the text has no point"),
         ("scale", "scale factor P (optional, default 0)"), ("blanks_zero", "true: blanks count as zeros (optional, default false)")],
        f"x: {cls}, same size as text.",
        "x = ricemath.fortranio.parse_real_field('  1234', 6, 2)" if not suffix else
        "x = ricemath.fortranio.parse_real_field_f32('  1234', 6, 2)",
        "x = 12.340",
        f"if nargin < 4, scale = 0; end\nif nargin < 5, blanks_zero = false; end\n"
        f"x = ricemath.fortranio.internal.each('parse_real_field{suffix}', '{cls}', text, 'text', w, d, scale, blanks_zero);")
F[-2]["sig"] = "text, w, d, scale, blanks_zero"
F[-1]["sig"] = "text, w, d, scale, blanks_zero"
add("parse_int_field", "Read an Iw field as an int64.",
    [("text", T), ("w", "field width in characters"), ("blanks_zero", "true: blanks count as zeros (optional)")],
    "n: int64, same size as text.", "n = ricemath.fortranio.parse_int_field(' -12', 4)", "n = -12",
    "if nargin < 3, blanks_zero = false; end\nn = ricemath.fortranio.internal.each('parse_int_field', 'int64', text, 'text', w, blanks_zero);",
    "ricemath:fortranio:invalid_input for a bad digit; ricemath:fortranio:overflow above the int64 range.")
F[-1]["sig"] = "text, w, blanks_zero"
add("parse_radix_field", "Read a Bw, Ow or Zw field as a uint64.",
    [("text", T), ("w", "field width in characters"), ("radix", "2, 8 or 16"), ("blanks_zero", "true: blanks count as zeros (optional)")],
    "n: uint64, same size as text.", "n = ricemath.fortranio.parse_radix_field('ff', 2, 16)", "n = 255",
    "if nargin < 4, blanks_zero = false; end\nn = ricemath.fortranio.internal.each('parse_radix_field', 'uint64', text, 'text', w, radix, blanks_zero);",
    "ricemath:fortranio:invalid_input for a bad digit; ricemath:fortranio:overflow above 64 bits.")
F[-1]["sig"] = "text, w, radix, blanks_zero"
add("parse_logical_field", "Read an Lw field as a logical value.",
    [("text", T), ("w", "field width in characters")], "b: logical, same size as text.",
    "b = ricemath.fortranio.parse_logical_field('.false.', 7)", "b = 0",
    "b = ricemath.fortranio.internal.each('parse_logical_field', 'logical', text, 'text', w);")
add("digits_fixed", "Exact digits of a number with d places after the point.",
    [("x", "real number or array of them (no unit)"), ("d", "places after the point (count)")],
    "s: character row for a scalar x, otherwise a cell array of the size of x.",
    "s = ricemath.fortranio.digits_fixed(0.25, 1)", "s = 0.2",
    "s = ricemath.fortranio.internal.each('digits_fixed', 'cell', x, 'x', d);",
    "ricemath:fortranio:invalid_input when d is negative or not a whole number.")
add("digits_exp", "n significant digits of a number and its decimal exponent.",
    [("x", "real number or array of them (no unit)"), ("n", "count of significant digits")],
    "[digits, e]: digits as for digits_fixed; e is the decimal exponent (double, same size as x).",
    "[digits, e] = ricemath.fortranio.digits_exp(12345, 3)", "digits = 123\ne = 4",
    "[digits, e] = ricemath.fortranio.internal.each2('digits_exp', x, 'x', n);",
    "ricemath:fortranio:invalid_input when n is negative or not a whole number.")
add("expand_tabs", "Replace each tab by blanks up to the next multiple of 8 columns.",
    [("text", T)], "s: character row, or cell array of the size of text.",
    "s = ricemath.fortranio.expand_tabs(sprintf('a\\tb'))", "s = a       b",
    "s = ricemath.fortranio.internal.each('expand_tabs', 'cell', text, 'text');")
add("trim", "Remove the blanks at the end of a text, as Fortran TRIM does.",
    [("text", T)], "s: character row, or cell array of the size of text.",
    "s = ricemath.fortranio.trim('ab   ')", "s = ab",
    "s = ricemath.fortranio.internal.each('trim', 'cell', text, 'text');")
add("format_read", "Read values from text records with a FORMAT.",
    [("format", "FORMAT text, for example '(I5,F8.3)'"), ("records", "character row with one record per line, or a cell array of records"),
     ("kinds", "cell array with one entry per value: " + KINDS)],
    "values: cell array with one value per kind (int32, int64, single, double, complex, logical or character row).",
    "v = ricemath.fortranio.format_read('(I3,F7.2)', '  5   0.50', {'int8', 'real8'})", "v =\n{\n  [1,1] = 5\n  [1,2] = 0.5000\n}",
    "values = ricemath.fortranio.internal.read_values('format_read', format, ...\n    ricemath.fortranio.internal.records_text(records), kinds);",
    "ricemath:fortranio:invalid_input for a bad FORMAT or a bad input field; the message has the position.")
add("format_write", "Write values with a FORMAT.",
    [("format", "FORMAT text, for example '(I3,F7.2)'"), ("values", "cell array of int32, int64, single, double, complex, logical or character row values")],
    "records: cell array of character rows, one for each record.",
    "r = ricemath.fortranio.format_write('(I3,F7.2)', {int64(5), 0.5})", "r =\n{\n  [1,1] =   5   0.50\n}",
    "records = ricemath.fortranio.internal.write_values('format_write', format, values);",
    "ricemath:fortranio:invalid_input for a bad FORMAT or a value the FORMAT cannot write.")
add("list_read", "Read values from list-directed text.",
    [("text", "character row"), ("kinds", "cell array with one entry per value: " + KINDS),
     ("decimal_comma", "true: the decimal mark is a comma (optional, default false)")],
    "[values, defaulted]: values as for format_read; defaulted is true where a null item left the value zero.",
    "v = ricemath.fortranio.list_read('1, 2.5, abc', {'int8', 'real8', 'text:3'})", "v =\n{\n  [1,1] = 1\n  [1,2] = 2.5000\n  [1,3] = abc\n}",
    "if nargin < 3, decimal_comma = false; end\n[values, defaulted] = ricemath.fortranio.internal.read_values('list_read', text, decimal_comma, kinds);",
    "ricemath:fortranio:invalid_input for text that is not a list of values of the given kinds.")
add("list_write", "Write values in list-directed form.",
    [("values", "cell array of int32, int64, single, double, complex, logical or character row values"),
     ("line_length", "longest output line in characters (optional, default 80)")],
    "records: cell array of character rows, one for each line.",
    "r = ricemath.fortranio.list_write({int64(1), 2.5})", "r =\n{\n  [1,1] =            1   2.5000000000000000\n}",
    "if nargin < 2, line_length = 80; end\nrecords = ricemath.fortranio.internal.write_values('list_write', values, line_length);",
    "ricemath:fortranio:invalid_input for a value of a class that has no Fortran kind.")
add("records_read", "Split the bytes of an unformatted sequential file into records.",
    [("data", "uint8 array: the bytes of the file"), ("marker", "length marker size in bytes: 4 or 8 (optional, default 4)"),
     ("big_endian", "true: marker is big endian (optional, default false)")],
    "records: column cell array; each cell is a uint8 row with the bytes of one record.",
    "r = ricemath.fortranio.records_read(uint8([4 0 0 0 1 2 3 4 4 0 0 0]))", "r =\n{\n  [1,1] =\n\n     1   2   3   4\n\n}",
    "if nargin < 2, marker = 4; end\nif nargin < 3, big_endian = false; end\nrecords = ricemath_fortranio_mex('records_read', data, marker, double(logical(big_endian)));",
    "ricemath:fortranio:invalid_input for a damaged file; the message has the byte position.")
add("records_write", "Join records into the bytes of an unformatted sequential file.",
    [("records", "cell array of uint8 arrays, one for each record"), ("marker", "length marker size in bytes: 4 or 8 (optional, default 4)"),
     ("big_endian", "true: marker is big endian (optional, default false)")],
    "data: uint8 row: the bytes of the file.",
    "d = ricemath.fortranio.records_write({uint8([1 2 3 4])})", "d =\n\n    4   0   0   0   1   2   3   4   4   0   0   0\n",
    "if nargin < 2, marker = 4; end\nif nargin < 3, big_endian = false; end\ndata = ricemath_fortranio_mex('records_write', records, marker, double(logical(big_endian)));",
    "ricemath:fortranio:invalid_input when records is not a cell array of uint8 arrays.")
OPT = ("options", "struct with the fields abs_tol, rel_tol, printed_digits, nan_equal and exact_blanks (all optional); no argument means exact numbers")
add("compare_text", "Compare two texts by their numbers.",
    [("a", "character row"), ("b", "character row"), OPT],
    "[equal, report]: equal is true when the texts agree; report is a character row that lists the differences.",
    "eq = ricemath.fortranio.compare_text('x = 1.0', 'x = 1.0000001', struct('rel_tol', 1e-3))", "eq = 1",
    "if nargin < 3, options = []; end\n[equal, report] = ricemath_fortranio_mex('compare_text', a, b, ricemath.fortranio.internal.options(options));")
for suffix, cls in (("", "double"), ("_f32", "single")):
    add("compare_arrays" + suffix, f"Compare two {cls} arrays of the same size.",
        [("a", f"{cls} array"), ("b", f"{cls} array of the size of a"), OPT],
        "[equal, report]: equal is true when all elements agree; report lists the differences.",
        "eq = ricemath.fortranio.compare_arrays([1 2 3], [1 2 3.5])", "eq = 0",
        f"if nargin < 3, options = []; end\n[equal, report] = ricemath_fortranio_mex('compare_arrays{suffix}', a, b, ricemath.fortranio.internal.options(options));")
add("replay_report", "Replay recorded calls against their recorded outputs.",
    [("cases", "recorded cases as text or a uint8 array"), ("abs_tol", "absolute tolerance (optional, default 0)"),
     ("rel_tol", "relative tolerance (optional, default 0)")],
    "[equal, report]: equal is true when all outputs agree within the tolerances; report is a character row.",
    "[eq, rep] = ricemath.fortranio.replay_report(fileread('cases.txt'))", "eq = 1",
    "if nargin < 2, abs_tol = 0; end\nif nargin < 3, rel_tol = 0; end\n[equal, report] = ricemath_fortranio_mex('replay_report', cases, abs_tol, rel_tol);")

NO_ERR = {"compare_text", "compare_arrays", "compare_arrays_f32", "replay_report"}
for f in F:
    f.setdefault("sig", ", ".join(n for n, _ in f["inputs"]))
    outs = f["outputs"].split(":")[0]
    f["outvars"] = outs.strip()
    if f["name"] in NO_ERR:
        f["errors"] = "ricemath:fortranio:invalid_input when an argument is not of the stated class or size; the message has the argument name."


def mfile(f):
    outs = f["outvars"].replace("[", "").replace("]", "").split(", ")
    lhs = "[" + ", ".join(o.split(":")[0] for o in outs) + "]" if len(outs) > 1 else outs[0]
    h = [f"%{f['name'].upper()} {f['line']}", "%", f"%   {f['example']}", "%", "%Inputs"]
    h += [f"%   {n}: {d}" for n, d in f["inputs"]]
    h += ["%", "%Outputs", f"%   {f['outputs']}", "%", "%Errors", f"%   {f['errors']}"]
    code = f"function {lhs} = {f['name']}({f['sig']})\n" + "\n".join(h) + "\n" + f["body"] + "\nend\n"
    return code


def gen_list_files():
    out = {}
    for f in F:
        out[PKG / (f["name"] + ".m")] = mfile(f)
    out[PKG / "+internal" / "each.m"] = EACH
    out[PKG / "+internal" / "each2.m"] = EACH2
    out[PKG / "+internal" / "options.m"] = OPTIONS
    out[PKG / "+internal" / "records_text.m"] = RECORDS_TEXT
    out[PKG / "+internal" / "read_values.m"] = READ_VALUES
    out[PKG / "+internal" / "write_values.m"] = WRITE_VALUES
    out[ROOT / "matlab" / "README.md"] = _pages().fix_page(readme())
    return out


EACH = r"""function out = each(op, cls, a, aname, varargin)
%EACH Call the gateway for each element of a. Internal: not part of the interface.
%   Text input is a character row or a cell array of them; number input is a real array.
%   Extra arguments are scalars or arrays of the size of a.
if ischar(a) && size(a, 1) <= 1
    items = {a};
    wrap = false;
elseif iscell(a)
    items = a;
    wrap = true;
elseif (isnumeric(a) || islogical(a)) && isreal(a)
    items = num2cell(double(a));
    wrap = numel(a) ~= 1;
else
    error('ricemath:fortranio:invalid_input', '%s: must be a character row, a cell array of them, or a real array', aname);
end
n = numel(items);
for j = 1:numel(varargin)
    if numel(varargin{j}) ~= 1 && numel(varargin{j}) ~= n
        error('ricemath:fortranio:length', '%s: argument %d must be one value or the size of the first argument', aname, j + 1);
    end
end
if strcmp(cls, 'cell')
    out = cell(size(items));
else
    out = zeros(size(items), cls);
end
for k = 1:n
    p = cell(1, numel(varargin));
    for j = 1:numel(varargin)
        if numel(varargin{j}) == 1, p{j} = varargin{j}(1); else, p{j} = varargin{j}(k); end
    end
    v = ricemath_fortranio_mex(op, items{k}, p{:});
    if strcmp(cls, 'cell'), out{k} = v; else, out(k) = v; end
end
if strcmp(cls, 'cell') && ~wrap
    out = out{1};
end
end
"""

EACH2 = r"""function [first, second] = each2(op, a, aname, p)
%EACH2 Call a gateway operation with two outputs for each element of a real array. Internal.
if ~((isnumeric(a) || islogical(a)) && isreal(a))
    error('ricemath:fortranio:invalid_input', '%s: must be a real array', aname);
end
n = numel(a);
if numel(p) ~= 1 && numel(p) ~= n
    error('ricemath:fortranio:length', '%s: the count must be one value or the size of the first argument', aname);
end
first = cell(size(a));
second = zeros(size(a));
for k = 1:n
    if numel(p) == 1, q = p; else, q = p(k); end
    [first{k}, second(k)] = ricemath_fortranio_mex(op, double(a(k)), q);
end
if n == 1
    first = first{1};
end
end
"""

OPTIONS = r"""function v = options(s)
%OPTIONS Turn an options struct into the vector of the gateway. Internal.
if isempty(s)
    v = [];
    return
end
if ~isstruct(s)
    error('ricemath:fortranio:invalid_input', 'options: must be a struct');
end
names = {'abs_tol', 'rel_tol', 'printed_digits', 'nan_equal', 'exact_blanks'};
v = zeros(1, 5);
for k = 1:5
    if isfield(s, names{k}), v(k) = double(s.(names{k})); end
end
extra = setdiff(fieldnames(s), names);
if ~isempty(extra)
    error('ricemath:fortranio:invalid_input', 'options: unknown field %s', extra{1});
end
end
"""

RECORDS_TEXT = r"""function s = records_text(records)
%RECORDS_TEXT Join records into text with one newline after each record. Internal.
if iscellstr(records)
    s = sprintf('%s\n', records{:});
elseif ischar(records) && size(records, 1) <= 1
    s = records;
    if ~isempty(s) && s(end) ~= newline, s(end + 1) = newline; end
else
    error('ricemath:fortranio:invalid_input', 'records: must be a character row or a cell array of character rows');
end
end
"""

READ_VALUES = r"""function [values, defaulted] = read_values(op, varargin)
%READ_VALUES Run a read operation and build the cell array of values. Internal.
%   The last argument is the cell array of kinds.
kinds = varargin{end};
if ~iscell(kinds)
    error('ricemath:fortranio:invalid_input', 'kinds: must be a cell array');
end
codes = zeros(1, numel(kinds));
widths = zeros(1, numel(kinds));
names = {'int4', 'int8', 'real4', 'real8', 'complex4', 'complex8', 'logical'};
for k = 1:numel(kinds)
    kd = kinds{k};
    if ~ischar(kd), error('ricemath:fortranio:invalid_input', 'kinds: each entry must be text'); end
    if strncmp(kd, 'text:', 5)
        codes(k) = 7;
        widths(k) = str2double(kd(6:end));
        if ~(widths(k) >= 0), error('ricemath:fortranio:invalid_input', 'kinds: bad text width in %s', kd); end
    else
        idx = find(strcmp(kd, names));
        if isempty(idx), error('ricemath:fortranio:invalid_input', 'kinds: unknown kind %s', kd); end
        codes(k) = idx - 1;
    end
end
args = [varargin(1:end-1), {codes, widths}];
if strcmp(op, 'list_read')
    [ii, rr, mm, tt, dd] = ricemath_fortranio_mex(op, args{:});
    defaulted = logical(dd);
else
    [ii, rr, mm, tt] = ricemath_fortranio_mex(op, args{:});
    defaulted = [];
end
values = cell(1, numel(kinds));
for k = 1:numel(kinds)
    switch codes(k)
        case 0, values{k} = int32(ii(k));
        case 1, values{k} = ii(k);
        case 2, values{k} = single(rr(k));
        case 3, values{k} = rr(k);
        case 4, values{k} = single(complex(rr(k), mm(k)));
        case 5, values{k} = complex(rr(k), mm(k));
        case 6, values{k} = ii(k) ~= 0;
        otherwise, values{k} = tt{k};
    end
end
end
"""

WRITE_VALUES = r"""function records = write_values(op, varargin)
%WRITE_VALUES Run a write operation and split the text into records. Internal.
%   Arguments: leading text arguments, then values (a cell array), then trailing numbers.
if strcmp(op, 'format_write')
    lead = varargin(1); values = varargin{2}; tail = {};
else
    lead = {}; values = varargin{1}; tail = varargin(2:end);
end
if ~iscell(values)
    error('ricemath:fortranio:invalid_input', 'values: must be a cell array');
end
n = numel(values);
codes = zeros(1, n); ii = zeros(1, n, 'int64'); rr = zeros(1, n); mm = zeros(1, n); tt = cell(1, n);
for k = 1:n
    v = values{k};
    tt{k} = '';
    if ischar(v) && size(v, 1) <= 1
        codes(k) = 7; tt{k} = v;
    elseif islogical(v) && isscalar(v)
        codes(k) = 6; ii(k) = int64(v);
    elseif isa(v, 'int32') && isscalar(v)
        codes(k) = 0; ii(k) = int64(v);
    elseif isa(v, 'int64') && isscalar(v)
        codes(k) = 1; ii(k) = v;
    elseif isa(v, 'single') && isscalar(v)
        codes(k) = 2 + 2 * ~isreal(v); rr(k) = double(real(v)); mm(k) = double(imag(v));
    elseif isa(v, 'double') && isscalar(v)
        codes(k) = 3 + 2 * ~isreal(v); rr(k) = real(v); mm(k) = imag(v);
    else
        error('ricemath:fortranio:invalid_input', 'values: entry %d has no Fortran kind (use int32, int64, single, double, logical or text)', k);
    end
end
s = ricemath_fortranio_mex(op, lead{:}, codes, ii, rr, mm, tt, tail{:});
records = strsplit(s, "\n", 'CollapseDelimiters', false);
records = records(1:end-1);
end
"""


def _pages() -> object:
    """Load tools/gen_pages.py by path: the language line and the footer come from there."""
    spec = importlib.util.spec_from_file_location("gen_pages", ROOT / "tools" / "gen_pages.py")
    if spec is None or spec.loader is None:
        msg = "cannot load tools/gen_pages.py"
        raise ImportError(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def readme():
    r = []
    r.append("""# fortranio for MATLAB and Octave

`fortranio` reads and writes the text and binary files of Fortran programs. It reads numbers the way Fortran does, writes
them with a FORMAT, reads and writes list-directed text, splits unformatted record files, compares two outputs by their
numbers, and replays recorded calls. This folder holds the MATLAB and Octave package `+ricemath/+fortranio`.

## Install

You need a C compiler and the C library of this repository (`libricemath_fortranio_capi.a`, built with
`cargo build --release -p ricemath-fortranio-capi`). Then build the MEX file once.

In Octave:

```text
mkoctfile --mex -I../capi/include src/ricemath_fortranio_mex.c ../target/release/libricemath_fortranio_capi.a -lpthread -ldl -lm -o ricemath_fortranio_mex.mex
```

In MATLAB, use `mex` with the same files and libraries. Then add this folder to the path:

```text
addpath('matlab')
```

Call each function as `ricemath.fortranio.<name>`.

## Example

```matlab
x = ricemath.fortranio.parse_real_field('  1234', 6, 2)
r = ricemath.fortranio.format_write('(I3,F7.2)', {int64(5), 0.5})
try
    ricemath.fortranio.parse_real_free('abc');
catch err
    disp(err.identifier)
    disp(err.message)
end
```

Output:

```text
x = 12.340
r =
{
  [1,1] =   5   0.50
}
ricemath:fortranio:invalid_input
ricemath_fortranio_mex: text: unknown word, expected inf, infinity or nan (position 0)
```

## Arrays

A function that reads one text works on a cell array of texts and gives an array of the same size. A function that
writes digits works on a real array. A scalar input gives a scalar result.

## Errors

Each error has the identifier `ricemath:fortranio:<kind>`. The kind is one of `invalid_input` (the input is not valid),
`length` (a size is wrong), `overflow` (a value does not fit its type), `null_pointer` or `internal` (a fault in the
library: please report it). The message names the argument and the reason. For text it ends with the position of the
first bad character, counted from 0.

## Functions

Every function of the C library has a function here. The functions `format_parse`, `format_free`, `records_new`,
`records_next`, `records_free`, `writer_new`, `writer_write`, `writer_bytes` and `writer_free` of the C library hold a
handle. Here, `format_read` and `format_write` parse the FORMAT for each call, `records_read` replaces the reader, and
`records_write` replaces the writer, so no handle is needed.
""")
    for f in F:
        r.append(f"### `{f['name']}`\n\n{f['line']}\n")
        for n, d in f["inputs"]:
            r.append(f"- Input `{n}`: {d}.")
        r.append(f"- Result: {f['outputs']}")
        r.append(f"- Errors: {f['errors']}\n")
    r.append("""## Release notes

- 0.1.0: first release of the MATLAB and Octave package. It has one function for each function of the C library, a MEX
  gateway, and errors with the identifier `ricemath:fortranio:<kind>`.
""")
    return "\n".join(r)


def main():
    files = gen_list_files()
    bad = False
    for p, text in files.items():
        if "--check" in sys.argv:
            if not p.exists() or p.read_text() != text:
                print(f"gen_matlab: {p.relative_to(ROOT)} differs: run python3 -I tools/gen_matlab.py")
                bad = True
        else:
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(text)
    if bad:
        sys.exit(1)
    if "--check" in sys.argv:
        print("matlab files: as generated")


main()
