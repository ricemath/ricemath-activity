I will inspect the COBOL call declarations and existing replay coverage for the thirteen named C functions.
I will add only the missing COBOL interface documentation/declarations and any required replay checks.
I will regenerate the COBOL gap list and run focused language and documentation checks.
The full gate is reserved for factory merge tests by the task instructions.
Confirmed existing calls for four composition derivatives and version; the six UNIFAC derivative functions and two sizing helpers need replay coverage. Added failing Rust checks for the thirteen public call sections and generated gaps.
Added all thirteen call sections and RMDCALL copybook paragraphs. Added a COBOL replay of generated UNIFAC derivative references and enabled it in the COBOL runner. mw-test fails in its Cargo argument translation, so focused Rust tests use cargo directly.
The UNIFAC replay first exposed GnuCOBOL decimal arithmetic on negative zero; normalized it as the existing replay does. The unchanged functions program has three stale comparison failures outside this task; added a derivatives argument to run its existing relevant paragraphs and strengthened its version-pointer check. Corrected sizing docs to describe saturation.
UNIFAC replay now passes all 66 generated rows; the existing composition/version paragraphs pass 14 checks in focused mode. Added an independent gate part to run these tests. Language checker and page checks pass; running strict lint and existing uncertainty replay next.
