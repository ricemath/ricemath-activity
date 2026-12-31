I will inspect the COBOL call declarations and existing replay coverage for the thirteen named C functions.
I will add only the missing COBOL interface documentation/declarations and any required replay checks.
I will regenerate the COBOL gap list and run focused language and documentation checks.
The full gate is reserved for factory merge tests by the task instructions.
Confirmed existing calls for four composition derivatives and version; the six UNIFAC derivative functions and two sizing helpers need replay coverage. Added failing Rust checks for the thirteen public call sections and generated gaps.
Added all thirteen call sections and RMDCALL copybook paragraphs. Added a COBOL replay of generated UNIFAC derivative references and enabled it in the COBOL runner. mw-test fails in its Cargo argument translation, so focused Rust tests use cargo directly.
