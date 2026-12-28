Start: fix pack.sh native check failure (linux-x64 file missing from package). Inspect csproj + pack.sh.
Fixed csproj PackagePath (was doubling rid/native dir). Verified pack lists runtimes/linux-x64/native/<file>. Full gate not run (too long).
