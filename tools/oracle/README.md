# tools/oracle

Python tools that make the fixtures. They need mpmath and numpy (the oracle environment of the owner). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | Every model written once over two number backends: `Mp` (mpmath; routes O and S) and `F64` (numpy float64 in the operation order of the module docs: the float mirror that sets the tolerance factor `k` of each key). It is not code under test. |
| `gen_fixtures.py` | The cases (invented test inputs), the rows, route S (the derivative of N gE/(R t) at 250 digits; the sum of x ln gamma; bubble against dew), and the files `cases.tsv`, `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ, when an exact 0 of the oracle is not 0 in the mirror, or when an iteration of the mirror does not converge. |

Run from the repository root (about 25 seconds):

```
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails until
the generator is run again. Function rows do not run it and do not edit this directory.
