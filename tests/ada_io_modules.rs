//! The Ada port has an Ada function for each public function of the list-directed, namelist and unformatted modules, and its page
//! says which modules are complete and which are not yet ported.

use std::fs;

/// (Rust function, Ada subprogram) for each public function of src/list.rs and src/namelist.rs.
const MAP: &[(&str, &str)] = &[
    ("read_list", "Read_List"),
    ("read_list_with", "Read_List"),
    ("write_list", "Write_List"),
    ("parse", "Parse+Parse_Rules"),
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
    // src/unformatted.rs; each entry lists every Ada subprogram that the Rust function needs (joined by +)
    ("bytes", "Marker_Bytes+Get_Bytes"),
    (
        "new",
        "New_Layout+New_Records+New_Writer+New_Direct_File+Open_File_Records+New_Reader+New_Encoder",
    ),
    ("position", "Position+Reader_Position"),
    ("with_max_subrecord", "With_Max_Subrecord"),
    ("write_record", "Write_Record"),
    ("as_bytes", "As_Bytes+Encoded_Bytes"),
    ("into_bytes", "Into_Bytes"),
    ("flush_to", "Flush_To"),
    ("detect_layout", "Detect_Layout"),
    ("record_bytes", "Record_Bytes"),
    ("offset", "Offset"),
    ("record", "Record_At"),
    ("record_count", "Record_Count"),
    ("read_from", "Read_From"),
    ("for_record", "For_Record"),
    ("remaining", "Remaining"),
    ("seek", "Seek"),
    ("get", "Get_Int+Get_Real"),
    ("get_array", "Get_Int_Array+Get_Real_Array"),
    ("complex", "Get_Complex"),
    ("logical", "Get_Logical"),
    ("text", "Get_Text"),
    ("finish", "Finish"),
    ("read_fields", "Read_Fields"),
    ("put", "Put_Int+Put_Real"),
    ("put_slice", "Put_Int_Array+Put_Real_Array"),
    ("put_complex", "Put_Complex"),
    ("put_logical", "Put_Logical"),
    ("put_text", "Put_Text"),
    ("parse_layout", "Parse_Layout"),
    // src/compare.rs
    ("difference_count", "Difference_Count"),
    ("to_text", "To_Text"),
    ("to_json", "To_Json"),
    ("compare_text", "Compare_Text"),
    ("compare_arrays", "Compare_Arrays"),
    ("compare_arrays_f32", "Compare_Arrays_F32"),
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
    ) + &fs::read_to_string("ada/src/ricemath_fortranio-unformatted.ads").unwrap()
        + &fs::read_to_string("ada/src/ricemath_fortranio-compare.ads").unwrap();
    for file in [
        "src/list.rs",
        "src/namelist.rs",
        "src/unformatted.rs",
        "src/compare.rs",
    ] {
        for name in public_functions(file) {
            let (_, ada_name) = MAP
                .iter()
                .find(|(r, _)| *r == name)
                .unwrap_or_else(|| panic!("{file}: `{name}` has no Ada function in the table"));
            for one in ada_name.split('+') {
                assert!(
                    ada.contains(&format!("function {one} "))
                        || ada.contains(&format!("function {one}\n"))
                        || ada.contains(&format!("procedure {one} "))
                        || ada.contains(&format!("procedure {one}\n"))
                        || ada.contains(&format!("function {one};")),
                    "{name}: no Ada subprogram {one}"
                );
            }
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
fn page_names_complete_modules_and_no_missing_part_2_module() {
    let page = fs::read_to_string("ada/README.md").unwrap();
    assert!(page.contains(
        "Numbers, FORMAT, list-directed, namelist, unformatted and compare are complete"
    ));
    assert!(page.contains("`Ricemath_Fortranio.Namelist`"));
    assert!(page.contains("`Ricemath_Fortranio.Compare`"));
    assert!(page.contains("No module of part 2 is missing"));
    assert!(!page.contains("not yet ported, it follows"));
    assert!(!page.contains("compare fixtures"));
    assert!(page.contains("3000 added lines"));
}
