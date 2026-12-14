import sys

sys.path.insert(0, "python")
import pyrmathactivity as a

print(a.__version__)
i = a.Interaction(2, [0, -0.3, 0.2, 0], [0, -150, -420, 0])
print(i)
try:
    a.margules_ln_gamma(1, 1, 2)
except Exception as e:
    print(type(e).__mro__, e.status, e.kind, e.kind_name, e.name, e.reason, e.position)
print(a.margules_ln_gamma(0.5, 0.8, 0.3), a.margules_stability(0.5, 0.8, 0.3))
print(a.margules_ln_gamma_dx(0.5, 0.8, 0.3))
print(a.unifac_work_len(2, 3))
print(a.nrtl_ln_gamma_dn(a.Interaction(2,[0,0.5,0.8,0]), [0,0.3,0.3,0], 330, [0.4,0.6], [0.0]*4, [0.0]*4))
print(a.bubble_pressure([1e5, 5e4], [0.4, 0.6], lambda x, out: out.__setitem__(slice(None), [0.0, 0.0]), [0.0, 0.0]))
