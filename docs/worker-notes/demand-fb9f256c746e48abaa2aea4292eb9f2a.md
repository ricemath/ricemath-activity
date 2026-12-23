Plan: pack csharp/src as NuGet RiceMath.Activity (metadata, readme, xml doc, runtimes/<rid>/native from NativeRoot property),
add csharp/package-replay consumer project (same test sources, PackageReference from target/nuget), nuget.yml (copy of maven.yml shape),
gate steps: pack, metadata check, nuget.yml check, replay from package with no library variable. Loader gets a portable rid (linux-x64) because
RuntimeInformation.RuntimeIdentifier gives distro rids. README: install line + platforms (win-arm64 not built).
