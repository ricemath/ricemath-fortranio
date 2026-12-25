# Methods of value.rs

## Error new

Calculates: an `Error` from a kind, a byte position and a reason.

Steps: the three values are stored; the reason is copied to an owned `String`. Range and errors: none.

Source: a definition (a constructor).

## ValueRef to_value

Calculates: the owned `Value` of a borrowed `ValueRef`.

Steps: the variants correspond one to one (`Int`, `Int4`, `Real4`, `Real8`, `Complex4`, `Complex8`, `Logical`,
`Text`). Numbers are copied bit for bit; `Text` is copied to a `String`. Range and errors: none.

Source: a definition (a conversion).

## Value as_ref

Calculates: the borrowed `ValueRef` of an owned `Value`.

Steps: a `match` on the variant; numbers are copied, `Text` borrows its `String`. Range and errors: none.

Source: a definition (a conversion), the inverse of `ValueRef::to_value`.
