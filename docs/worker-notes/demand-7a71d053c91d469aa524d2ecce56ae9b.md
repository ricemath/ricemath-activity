I will inspect the plan, permitted sources, and existing Ada packages.
I will add failing Ada tests before implementing the required UNIFAC support.
I will keep changes within the row limit and use the continuation boundary if needed.
I will run focused Ada checks and the declared project gate.
The failing AUnit build confirms the shared package is absent; I added constructor and residual tests first. The public model ports need a continuation to respect 400 added lines.
The AUnit suite passes for Float and Long_Float. Shared group checks match Rust messages, and residuals match an independent group-energy derivative; I will now run the full gate.
The focused suite passes with the final support API. The full gate is compiling Rust tests; no fixture or parameter data changed. The remaining row must add both public model packages and their complete fixture/property replays.
