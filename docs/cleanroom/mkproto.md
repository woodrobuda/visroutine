<!-- Copyright 2026 Roy Woods. SPDX-License-Identifier: Apache-2.0. Track: public (clean-room, from manuals) -->
# mkproto (clean-room spec)

Sources: D7, D8, D15 (see CLEANROOM_PROVENANCE.md). Fidelity: close match for the task as documented; output formatting INFERRED.
Spec and code were written in the same session from the documents listed only; no Khoros source code was consulted.

## What the documents say (paraphrased)
- D7/D8 (software-development FAQs, migration toolbox list) name mkproto as the tool that produces ANSI-style prototypes for functions, as an aid when moving Khoros 1 C code to Khoros 2.
- D15 (ISO C) defines function definitions in both prototype form and the old identifier-list form with separate parameter declarations.

## Behaviour implemented
- Reads C files, ignores comments, string/char literals and preprocessor lines, and finds every function definition at file scope.
- Prints one prototype per definition, `return-type name(params);`, in file order.
- Old-style definitions are converted: each identifier gets the type from its declaration; undeclared ones default to `int` (as old C did). An empty parameter list becomes `(void)`.
- `static` functions are skipped unless `-s` is given.
- Limits (INFERRED scope): no macro expansion; function-pointer return types are not handled.
