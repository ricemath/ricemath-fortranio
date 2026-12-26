Plan: fortran/ fpm package (iso_c_binding) over capi header: compare_text, compare_arrays(_f32), replay_report; rm_capture copied in.
Test replays tests/data/capture.out fixtures and compares to C results. Gate step added. No check_pages.py / under-construction.md exist: page only.
- layout detection and DATCOM reader are not in the C header: named as left out on the page.
- wrote src, test, README, gate step; running gate
