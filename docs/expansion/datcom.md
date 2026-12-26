# datcom: signatures

```rust
// src/datcom/input.rs (feature "datcom")
pub struct Card(pub usize);                 // the line; equal for all values
pub enum Value { Null, Word(String), Text(String) }
pub struct Var { pub name: String, pub start: Option<i64>, pub values: Vec<(usize, Value)>, pub card: Card }
pub struct Group { pub name: String, pub vars: Vec<Var>, pub card: Card }
pub struct Control { pub keyword: String, pub arg: String, pub card: Card }
pub enum Item { Group(Group), Control(Control) }
pub struct Case { pub items: Vec<Item>, pub next_case: bool }
pub struct DatcomDeck { pub cases: Vec<Case> }
pub struct Finding { pub card: usize, pub message: String }
impl DatcomDeck {
    pub fn parse(text: &str) -> Result<DatcomDeck, Error>;
    pub fn write(&self) -> String;
    pub fn resolved(&self, index: usize) -> Vec<Group>;
    pub fn check(&self) -> Vec<Finding>;
}
// src/datcom/output.rs
pub enum Cell { Num(f64), Ndm, Na, Stars, Blank, Same, Text(String) }
pub struct Condition { pub cells: Vec<Cell>, pub names: Vec<String>, pub units: Vec<String> }
pub struct Table { pub names: Vec<String>, pub rows: Vec<Vec<Cell>>, pub line: usize, pub last_line: usize, pub caption: String }
pub struct Series { pub label: String, pub cells: Vec<Cell>, pub line: usize }
pub struct Page { pub line: usize, pub kind: String, pub config: String, pub title: String, pub condition: Option<Condition>, pub tables: Vec<Table>, pub series: Vec<Series> }
pub struct UnknownPage { pub first_line: usize, pub last_line: usize, pub head: String }
pub struct DatcomOutput { pub pages: Vec<Page>, pub unknown: Vec<UnknownPage> }
impl DatcomOutput {
    pub fn parse(text: &str) -> Result<DatcomOutput, Error>;
    pub fn case_titles(&self) -> Vec<String>;
    pub fn to_csv(&self) -> String;
    pub fn to_json(&self) -> String;
}
```

Not written (next task): the variable lists of `WGPLNF`, `WGSCHR`, `HTPLNF`, `HTSCHR`, `VTPLNF`, `VTSCHR` (not in namelist.pdf; the check
does not test their names); a typed `get_real` for `Var`; the other tables of the output that the 11 samples do not have (the series
pages are read as `Series`, not as tables); a gfortran oracle for the writer (the task says it is not necessary); the capi, Python, Perl,
Ada and npm bindings of these functions.
