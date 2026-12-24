# Changing a contract

1. **Check that nobody else is on it:** "In progress" in [STATUS.md](../STATUS.md). Then write yourself in.
2. **Prefer an addition.** A new optional field, a new command, a new table mark. Old users keep working and other sessions are not disturbed.
3. **Write the specification first,** a few sentences are enough, then types, then test data. All in one commit.
4. **Is it breaking?** It is, if an existing module, file or program would misunderstand the new version, even if everything still compiles.
   - *Version 0:* allowed. Raise the version number, so that old modules are refused instead of misread.
   - *Version 1 and later:* write an adapter for the old version, and add an old example to the collection of old games or files. A decision record is needed.
5. **Bring the users along.** Breaking changes are made in one task checkout with every affected repository (`dev task new <name> --repos contracts,sdk,engine`). Then `dev check --dependents` and `dev test --dependents`.
6. **Merge from the bottom up:** contracts, sdk, engine, others. Nobody should find `main` broken for long.
7. **Record the set:** `dev lock write`, and clear "In progress".

**A contract page contains:** purpose, who writes and who reads, version, the exact format with numbered fields, limits, what a reader does with unknown or wrong data, and one complete example.

**A good contract** can be implemented by somebody who only has the page and the test data. It contains no type names of our libraries and no memory layout of Rust types, apart from fixed-layout records that are described byte by byte.
