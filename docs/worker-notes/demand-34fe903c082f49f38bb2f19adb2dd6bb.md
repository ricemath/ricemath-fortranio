I will inspect the crate features and allocation use against the audit point.
I will keep the crate no_std and place allocation behind an explicit feature if needed.
I will add focused Rust regression coverage and run the relevant checks offline.
The full gate is reserved for merge tests, as required by this task.
Confirmed all public modules use alloc; will preserve default API compatibility with a default alloc feature and make std/datcom imply it. Added a compiler regression that denies access to both alloc and std before changing the library.
