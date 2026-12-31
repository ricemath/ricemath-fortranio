I will inspect the crate features and allocation use against the audit point.
I will keep the crate no_std and place allocation behind an explicit feature if needed.
I will add focused Rust regression coverage and run the relevant checks offline.
The full gate is reserved for merge tests, as required by this task.
