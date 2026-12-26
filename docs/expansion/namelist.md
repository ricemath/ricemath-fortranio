# namelist: signatures

```rust
// src/namelist.rs
pub enum Dialect { Standard, Datcom }
pub struct ParseOptions { pub dialect: Dialect }
pub struct Namelist { pub groups: Vec<Group> }
pub struct Group { pub name: String, pub assignments: Vec<Assignment>, pub line: usize }
pub struct Assignment { pub parts: Vec<Part>, pub values: Vec<RawValue>, pub offset: usize, pub line: usize, pub column: usize }
pub struct Part { pub name: String, pub subs: Vec<Sub> }
pub enum Sub { Index(i64), Range(Option<i64>, Option<i64>, Option<i64>) }
pub enum Raw { Null, Word(String), Text(String), Complex(String, String) }
pub struct RawValue { pub repeat: usize, pub raw: Raw, pub offset: usize, pub line: usize, pub column: usize }
pub trait NamelistValue: Clone { fn from_raw(v: &RawValue) -> Result<Self, Error>; }   // f64, i64, bool, String, (f64, f64)
impl Namelist {
    pub fn parse(text: &str) -> Result<Namelist, Error>;
    pub fn parse_with(text: &str, options: &ParseOptions) -> Result<Namelist, Error>;
    pub fn select(&self, group: &str) -> Namelist;
    pub fn get_real(&self, name: &str, default: f64) -> Result<f64, Error>;       // also get_int, get_logical, get_text, get_complex
    pub fn get_array<T: NamelistValue>(&self, name: &str, shape: &[usize], default: T) -> Result<Vec<T>, Error>;
    pub fn get_array_from<T: NamelistValue>(&self, name: &str, shape: &[usize], lower: &[i64], default: T) -> Result<Vec<T>, Error>;
    pub fn write(&self, options: &WriteOptions) -> String;
    pub fn check(&self, schema: &Schema) -> Vec<Finding>;
}
pub struct WriteOptions { pub form: Form, pub dialect: Dialect }   // Form::{Gfortran, Plain}
pub struct Schema { pub entries: Vec<Entry> }
pub struct Entry { pub name: String, pub ty: Type, pub shape: Vec<usize>, pub min: Option<f64>, pub max: Option<f64>, pub unit: String }
pub struct Finding { pub kind: FindingKind, pub line: usize, pub column: usize, pub offset: usize, pub message: String, pub nearest: Option<String> }
```

Not done in this task (named here as the task text asks):
- The gfortran form does not break long lines; gfortran starts a new line when a line gets long.
- The gfortran form writes the type of a value by its text; there is no type argument, so a real written as `1` is an integer.
- `get_*` match a name with its subscripts as in the text; `s%x` does not apply to `s(2)%x`.
- No limits for text length, as no length is known to the parser; `get_text` does not pad.
- The DATCOM input and output of the task `FORTRANIO-DATCOM-INPUT-AND-OUTPUT-RS` uses the dialect, not written here.
