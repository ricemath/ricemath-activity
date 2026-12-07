I will examine the four reported binary and UNIFAC mutations within the authorized test scope.
I will add observable regression tests where possible and document code facts for equivalent mutations.
I will verify the focused tests and run tools/gate.sh without changing production code or fixtures.
All four sites match the previous row's equivalence table; added public boundary tests for signed zero and normalized absent groups. The initial mutation command needed target/ created; the full sweep is now running with two workers to respect the CPU limit.
