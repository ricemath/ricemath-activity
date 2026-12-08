import re
p='tests/common/mod.rs'
s=open(p).read()
a=s.index('/// Every data row of the fixture file of the type `T`.\n')
b=s.index('/// The rows of [`rows`], parsed')
s=s[:a]+s[b:]
s=s.replace('/// The rows of [`rows`], parsed once per test process: a parse in every [`replay`] call made\n','/// Every data row of the fixture file of the type `T`, parsed once per test process: a parse\n/// in every [`replay`] call made\n')
s=s.replace('pub(crate) fn cached_rows<','pub(crate) fn rows<')
a=s.index('/// Every case of `tests/fixtures/cases.tsv`.\n')
b=s.index('/// The cases of [`cases`], parsed')
s=s[:a]+s[b:]
s=s.replace('/// The cases of [`cases`], parsed once','/// Every case of `tests/fixtures/cases.tsv`, parsed once')
s=s.replace('fn cached_cases()','fn cases()').replace('cached_cases()','cases()').replace('cached_rows::<T>()','rows::<T>()')
open(p,'w').write(s)
p='tests/replay_guard.rs'
s=open(p).read()
s=s.replace('cached_rows','rows').replace('cached_cases','cases')
s=s.replace('common::rows::<T>().into_iter().map(|r| r.key).collect()','common::rows::<T>().iter().map(|r| r.key.clone()).collect()')
s=s.replace('        .into_iter()\n        .filter(pick)\n        .map(|r| r.key)\n','        .iter()\n        .filter(|r| pick(r))\n        .map(|r| r.key.clone())\n')
open(p,'w').write(s)
