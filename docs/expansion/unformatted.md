# unformatted: signatures (src/unformatted.rs)

```rust
pub enum Endian { Little, Big }                  pub enum MarkerSize { Four, Eight }
pub struct Layout { pub marker: MarkerSize, pub endian: Endian }   // Layout::ALL, Layout::new, Display
pub struct Records<'a>;       // Records::new(&[u8], Layout); Iterator<Item = Result<Cow<[u8]>, UnformattedError>>
pub struct RecordWriter;      // new(Layout), with_max_subrecord(n), write_record(&[u8]), as_bytes, into_bytes, flush_to (std)
pub enum Detection { One(Layout), Several(Vec<Layout>), NoMatch }
pub fn detect_layout(first: &[u8], file_len: u64) -> Detection;
pub struct DirectFile { pub record_length: usize, pub unit_bytes: usize }  // new, offset, record, record_count, write_record, read_from (std)
pub struct FileRecords<R: Read + Seek>;   // feature std; Iterator<Item = Result<Vec<u8>, UnformattedError>>
pub trait Element { const SIZE: usize; ... }   // i8 i16 i32 i64 f32 f64
pub struct RecordReader<'a>;  // new, for_record, get::<T>, get_array::<T>, complex::<T>, logical(kind), text(n), bytes(n),
                              // seek, position, remaining, finish, read_fields(&[FieldSpec], max)
pub type StreamCursor<'a> = RecordReader<'a>;
pub struct RecordEncoder;     // new, put, put_slice, put_complex, put_logical, put_text, as_bytes, into_bytes
pub enum Field { Int(u8), Real(u8), Complex(u8), Logical(u8), Text(usize) }   pub struct FieldSpec { repeat, field }
pub fn parse_layout(text: &str) -> Result<Vec<FieldSpec>, UnformattedError>;
pub struct UnformattedError { kind: UnformattedErrorKind, position: u64, record: usize, reason: String }
```

Not done in this task: a command line tool; named shortcuts such as `i32()` (use `get::<i32>()`); a check of a
record longer than 2 GiB (the tests use `-fmax-subrecord-length=16`); a layout detection that reads past the first
bytes given; the unit of `recl` with the gfortran option `-fno-...` for word counting is a parameter only, not tested
against gfortran (gfortran counts bytes).
