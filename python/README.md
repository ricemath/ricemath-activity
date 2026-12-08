# pyrmathactivity

Liquid activity coefficients (Wilson, NRTL, UNIQUAC, UNIFAC, regular solution, Margules,
van Laar) and modified Raoult bubble and dew pressure for Python 3.10+. The package calls
the `ricemath-activity` C library through ctypes; each platform wheel holds that library.

```sh
pip install pyrmathactivity
```

```python
import pyrmathactivity
```

Documentation: `docs/python.md` in the repository
<https://github.com/ricemath/ricemath-activity-rust>. Licence: MIT OR Apache-2.0.
