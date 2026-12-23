Plan: pack csharp/src as NuGet RiceMath.Activity (metadata, readme, xml doc, runtimes/<rid>/native from NativeRoot property),
add csharp/package-replay consumer project (same test sources, PackageReference from target/nuget), nuget.yml (copy of maven.yml shape),
gate steps: pack, metadata check, nuget.yml check, replay from package with no library variable. Loader gets a portable rid (linux-x64) because
RuntimeInformation.RuntimeIdentifier gives distro rids. README: install line + platforms (win-arm64 not built).
- 2026-12-23T21:23:10Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: .github/workflows/nuget.yml, csharp/README.md, csharp/package-replay/RiceMath.Activity.PackageReplay.csproj, csharp/package-replay/nuget.config, csharp/src/NativeLoader.cs, csharp/src/RiceMath.Activity.csproj, docs/worker-notes/demand-fb9f256c746e48abaa2aea4292eb9f2a.md, tools/gate.sh.
