import re

G = "https://github.com/ricemath/ricemath-activity/blob/main/docs/guide/numbers-with-an-uncertainty.md"

t = open("README.md").read()
sec = (
    "## Numbers with an uncertainty\n\n"
    "Everything above works with plain numbers. If an input is a measurement, each Margules, van Laar "
    "and electrolyte function has a form with the suffix `_u`. It takes a value and a standard deviation "
    "for each real input and gives the same value with a standard deviation:\n\n"
    "```rust\n"
    "let plain = margules_gibbs_excess(1.3_f64, 0.7, 0.35)?;\n"
    "let m = |v, s| Measured::new(v, s).unwrap();\n"
    "let r = margules_gibbs_excess_u(m(1.3, 0.01), m(0.7, 0.01), m(0.35, 0.005))?;\n"
    "// r.value equals plain; r.std_dev is the standard deviation of the result.\n"
    "```\n\n"
    f"The plain call does not change. [The guide]({G}) has the details.\n\n"
)
if "## Numbers with an uncertainty" not in t:
    t = t.replace("## Sources\n", sec + "## Sources\n", 1)
    open("README.md", "w").write(t)

p = "python/README.md"
t = open(p).read()
if t.index("## Uncertain numbers") < t.index("## Functions\n"):
    a = t.index("## Uncertain numbers\n")
    b = t.index("## Functions\n")
    s = t[a:b]
    t = t[:a] + t[b:]
    s = s.rstrip("\n") + f"\n\nThe [guide]({G}) has the details.\n\n"
    i = t.rfind("\n---\n**[justanyone")
    t = t[: i + 1] + s + t[i + 1 :]
    open(p, "w").write(t)

# link the guide from the language pages
link = f"\n\nSee the [guide on numbers with an uncertainty]({G}).\n"
for path in ["java/README.md", "wasm/js/README.md", "r/README.md", "docs/perl.md", "docs/matlab.md", "docs/excel.md"]:
    t = open(path).read()
    if "numbers-with-an-uncertainty" in t:
        continue
    m = re.search(r"^## (Numbers with an uncertainty|Uncertain numbers|Uncertainty)\n", t, re.M)
    if not m:
        print("no section in", path)
        continue
    nxt = re.search(r"^## ", t[m.end():], re.M)
    end = m.end() + (nxt.start() if nxt else len(t) - m.end())
    body = t[:end].rstrip("\n") + link + "\n"
    t = body + t[end:]
    open(path, "w").write(t)
