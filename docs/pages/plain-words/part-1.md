# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### size

**In plain words:** Tells you how many bytes a recorded value occupies when its size is fixed. Use it when reading saved program data; text needs its own length instead.

### count

**In plain words:** Counts the values in a recorded argument from the lengths of its dimensions. Use it to see how many entries a saved table holds.

### before_data

**In plain words:** Gives you the values saved before a routine ran, by reading their stored bytes. Use it to inspect the inputs from a past program run.

### after_data

**In plain words:** Gives you the values saved after a routine ran, by reading their stored bytes. Use it to inspect the results from a past program run.

### to_bytes

**In plain words:** Turns recorded values into bytes for the chosen storage form. Use it when preparing values to save in a file of recorded calls.

### new

**In plain words:** Gives you a reader for recorded calls after checking the opening lines of their file. Use it to open saved calls before reading them in order.

### next_call

**In plain words:** Gives you the next recorded call, or tells you the file has ended. Use it to work through a recording without holding the whole file in memory.

### encode_header

**In plain words:** Gives you the opening bytes for a file of recorded calls. Use it when starting a new recording before adding any calls.

### encode_call

**In plain words:** Turns a recorded call and its arguments into bytes without adding the file opening. Use it to add another call to a recording you have started.

### equal

**In plain words:** Answers whether the replayed results agree within the allowed differences and all required outputs were supplied. Use it to decide whether a replacement routine passed a comparison with saved results.

### to_text

**In plain words:** Gives you a readable replay report with the call count and details for each argument. Use it when you want to inspect how a replacement routine compared with saved results.

### replay

**In plain words:** Runs saved calls through a replacement routine and reports how its outputs differ from the recorded ones. Use it when checking a new version of an old program routine.

### reduce

**In plain words:** Chooses recorded calls with large differences and calls with the lowest and highest numeric inputs. Use it to select a smaller set of checks for a replacement routine.

### extract

**In plain words:** Gives you a new recording containing only the calls whose numbers you choose. Use it to keep a smaller file of useful examples from a longer run.

### parse

**In plain words:** Reads written comparison rules that choose which lines to ignore and how much numbers may differ. Use it when comparing reports that contain changing dates or rounded results.

### difference_count

**In plain words:** Counts numeric disagreements, text differences, and lines found in only one of the compared reports. Use it when you need a total of the reported differences.

### to_json

**In plain words:** Gives you the comparison report as text arranged for another program to read. Use it to pass counts and details of differences to a report viewer or another tool.

### compare_text

**In plain words:** Finds differences between reports by comparing their numbers as values and checking the surrounding text. Use it when program outputs print the same results in different number styles.

### compare_arrays

**In plain words:** Finds differences between matching lists or tables of numbers and gives their positions. Use it when comparing stored results directly rather than comparing printed reports.

### compare_arrays_f32

**In plain words:** Finds differences between matching tables stored with lower precision, including differences measured in their own smallest number steps. Use it when checking results saved with less space per number.

### write

**In plain words:** Gives you flight analysis input as text with grouped settings and control lines. Use it to save an input deck after reading or editing its contents.

### resolved

**In plain words:** Finds the settings in force for a chosen flight analysis case, including settings kept from earlier cases. Use it when a run reuses inputs across several cases.

### check

**In plain words:** Lists problems found in flight analysis input, such as unknown names, missing groups, or counts that disagree with their values. Use it to inspect an input deck before running the analysis.

### case_titles

**In plain words:** Lists the case titles from flight analysis output in their first appearance order, without repeats. Use it to see which cases a long report contains.

### to_csv

**In plain words:** Gives you flight analysis tables as text with commas separating the cells. Use it to move results into a spreadsheet while keeping labels for unavailable values.

### expand_tabs

**In plain words:** Gives you a line with spaces in place of tabs, keeping each following character at its tab stop. Use it before reading an old file whose fields depend on column positions.

### fixed_columns

**In plain words:** Splits a line into text fields with the widths you choose. Use it to read a table where columns have set widths rather than commas between them.

### read_formatted

**In plain words:** Reads values from text lines using Fortran layout instructions, treating missing characters at line ends as spaces. Use it to read a report with fixed column positions and known number styles.

### read_formatted_with

**In plain words:** Reads values using Fortran layout instructions and lets you reject lines that end too soon. Use it when a shortened report line should count as an error instead of gaining spaces.

### write_formatted

**In plain words:** Gives you text lines made from values using Fortran layout instructions, without line endings. Use it to prepare report rows with chosen widths, spacing, and number styles.

### write_formatted_to

**In plain words:** Writes values using Fortran layout instructions and adds a line ending after each record. Use it to send formatted report rows to a text destination.

### trim

**In plain words:** Gives you text with spaces removed from its end. Use it to clean a padded name from a Fortran file while keeping spaces at the start.

### read_list

**In plain words:** Reads values separated by spaces or commas and tells you which entries were set. Use it to load a simple data list while leaving existing entries unchanged where the list skips them.

### read_list_with

**In plain words:** Reads a data list with a choice of how decimal marks work. Use it for files that use a comma inside a number and semicolons between values.

### write_list

**In plain words:** Gives you text lines of values in the style of ordinary Fortran list output. Use it to prepare simple program output without writing detailed layout instructions.

### parse_with

**In plain words:** Reads named settings in groups with a choice of the accepted writing style. Use it to load either ordinary Fortran settings or the style used by flight analysis input files.

### select

**In plain words:** Gives you a copy containing only settings groups with the chosen name, ignoring letter case. Use it to read one group from a file that holds settings for several jobs.

### get_real

**In plain words:** Finds the latest numeric setting with the chosen name, allowing a fractional part, or gives your fallback if none was set. Use it to read a decimal setting from a configuration file.

### get_int

**In plain words:** Finds the latest whole number assigned to a named setting, or gives your fallback if none was set. Use it to read a count from a configuration file.

### get_logical

**In plain words:** Finds the latest true or false value assigned to a named setting, or gives your fallback if none was set. Use it to read whether an option is turned on in a configuration file.

### get_text

**In plain words:** Finds the latest text assigned to a named setting, or gives your fallback if none was set. Use it to read a label or file name from a configuration file.

### get_complex

**In plain words:** Finds the latest named setting holding a number with real and imaginary parts, or gives your fallback if none was set. Use it when reading settings for calculations that need both parts.

### digits_fixed_f32

**In plain words:** Writes a number in fixed form with the digits you ask for, rounding it once as a single-precision number. Use it when the saved numbers are single precision.

### digits_fixed_ratio

**In plain words:** Writes a whole number or an exact fraction in fixed form with the digits you ask for, without rounding it to a double first. Use it for integers too large for a double.

### digits_exp_f32

**In plain words:** Gives the digits of a single-precision number in exponent form and the power of ten, rounding it once. Use it when the saved numbers are single precision.

### digits_exp_ratio

**In plain words:** Gives the digits of a whole number or an exact fraction in exponent form and the power of ten, without rounding it to a double first. Use it for integers too large for a double.
