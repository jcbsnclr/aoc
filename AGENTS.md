# Agent instructions

## Do not solve day implementations

Do not implement, complete, or suggest solutions for any Advent of Code day in
this repository. This includes `part1`, `part2`, and any helper logic whose
purpose is to compute an answer.

Work on a day is limited to non-solution scaffolding: creating the module,
wiring the `Day` trait boilerplate, and registering it in `src/aocNN.rs`. If
asked to solve or complete a day, stop and ask the user for explicit
confirmation before touching any solving code.

## Stubs must stay stubs

When creating a new day stub:

- Do not write the `parse` function. Leave it unimplemented with a `// TODO`
  and a placeholder `Parsed` type.
- Do not fill in `part1` or `part2`; return `None` with a `// TODO`.
- Do not infer the input format, derive puzzle rules, or add parsing helpers.
- Only add what is needed for the day to compile and be registered.
