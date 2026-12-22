Plan: loader reads native/<os>-<arch>/<file> from jar into private temp dir; pom.xml; maven.yml; gate builds jar and replays; README.
Old loader path com/ricemath/activity/native/ is replaced; LoaderTest updated.
- 2026-12-22T22:47:49Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: .github/workflows/maven.yml, docs/worker-notes/demand-9807fbe7d88044d5ac39d9b8fdc4f63b.md, java/pom.xml, java/scripts/build_jar.sh, java/scripts/replay_jar.sh, java/src/main/java/com/ricemath/activity/NativeSupport.java, java/src/test/java/com/ricemath/activity/LoaderTest.java, tools/gate.sh.
