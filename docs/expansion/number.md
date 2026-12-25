# number: signatures (src/number.rs)

```rust
pub enum Blanks { Null, Zero }
pub fn parse_real_free(text: &str) -> Result<f64, Error>;
pub fn parse_real_free_f32(text: &str) -> Result<f32, Error>;
pub fn parse_real_field(text: &str, w: usize, d: usize, scale: i32, blanks: Blanks) -> Result<f64, Error>;
pub fn parse_real_field_f32(text: &str, w: usize, d: usize, scale: i32, blanks: Blanks) -> Result<f32, Error>;
pub fn parse_int_field(text: &str, w: usize, blanks: Blanks) -> Result<i64, Error>;
pub fn parse_radix_field(text: &str, w: usize, radix: u32, blanks: Blanks) -> Result<u64, Error>;
pub fn parse_logical_field(text: &str, w: usize) -> Result<bool, Error>;
pub fn digits_fixed(x: f64, d: usize) -> String;
pub fn digits_exp(x: f64, n: usize) -> (String, i32);
```

Not done in this task: complex number text, `Value` reading from a format (next tasks), digits for `f32` as a
separate function (convert to `f64`, which is exact).
