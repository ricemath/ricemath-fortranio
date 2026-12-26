//! The Ada port has an Ada function for each public function of the list-directed and namelist modules, and its page
//! says which modules are complete and which are not yet ported.

use std::fs;

/// (Rust function, Ada subprogram) for each public function of src/list.rs and src/namelist.rs.
const MAP: &[(&str, &str)] = &[
    ("read_list", "Read_List"),
    ("read_list_with", "Read_List"),
    ("write_list", "Write_List"),
    ("parse", "Parse"),
    ("parse_with", "Parse"),
    ("select", "Select_Group"),
    ("get_real", "Get_Real"),
    ("get_int", "Get_Int"),
    ("get_logical", "Get_Logical"),
    ("get_text", "Get_Text"),
    ("get_complex", "Get_Complex"),
    ("get_array", "Get_Real_Array"),
    ("get_array_from", "Get_Int_Array"),
    ("write", "Write"),
    ("check", "Check"),
];

fn public_functions(path: &str) -> Vec<String> {
    let text = fs::read_to_string(path).unwrap();
    text.lines()
        .filter_map(|l| l.trim_start().strip_prefix("pub fn "))
        .map(|rest| rest.split(['(', '<']).next().unwrap().to_string())
        .collect()
}

#[test]
fn each_rust_function_has_an_ada_function() {
    let ada = format!(
        "{}{}",
        fs::read_to_string("ada/src/ricemath_fortranio-list.ads").unwrap(),
        fs::read_to_string("ada/src/ricemath_fortranio-namelist.ads").unwrap()
    );
    for file in ["src/list.rs", "src/namelist.rs"] {
        for name in public_functions(file) {
            let (_, ada_name) = MAP
                .iter()
                .find(|(r, _)| *r == name)
                .unwrap_or_else(|| panic!("{file}: `{name}` has no Ada function in the table"));
            assert!(
                ada.contains(&format!("function {ada_name}"))
                    || ada.contains(&format!("procedure {ada_name}")),
                "{name}: no Ada subprogram {ada_name}"
            );
        }
    }
    assert!(
        ada.contains("Long_Float")
            || fs::read_to_string("ada/src/ricemath_fortranio.ads")
                .unwrap()
                .contains("Long_Float")
    );
}

#[test]
fn page_names_complete_and_not_yet_ported_modules() {
    let page = fs::read_to_string("ada/README.md").unwrap();
    assert!(page.contains("list-directed and namelist are complete"));
    assert!(page.contains("`Ricemath_Fortranio.Namelist`"));
    for module in ["unformatted", "compare"] {
        let line = page
            .lines()
            .find(|l| l.contains(module) && l.contains("not yet ported"))
            .unwrap();
        assert!(line.len() > 30, "{module}");
    }
    assert!(page.contains("3000 added lines"));
}
