# Language coverage

Each language package has the same functions as the C header. A function that a language cannot have is in the table with the reason. The table is empty when no function is left out.

| language | function | reason |
| --- | --- | --- |
| excel-xll | bubble_pressure | The C API requires an activity-logarithm callback function pointer and context; worksheet cells cannot supply a native callback. |
| excel-xll | dew_pressure | The C API requires an activity-logarithm callback function pointer and context during iteration; worksheet cells cannot supply a native callback. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
