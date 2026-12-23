# Example Project Timeline

Two example Gantt-style project timelines written in Markdown: a
plain-text Unicode chart and a [Mermaid](https://mermaid.js.org/) `gantt`
diagram (rendered inline on GitHub).

## Mermaid Gantt

```mermaid
gantt
    title Project Timeline
    dateFormat YYYY-MM-DD
    axisFormat %a %d %b

    section Phase 1
    Design             :done,    a1, 2026-01-05, 3d
    Core implementation:active,  a2, after a1, 4d

    section Phase 2
    Testing            :         a3, after a2, 2d
    Documentation      :         a4, after a2, 2d
    Release            :milestone, rel, after a3, 0d
```

Mermaid supports:

- Task dependencies (`after`, `until`) and milestone markers.
- Status flags: `done`, `active`, `crit`, and plain tasks.
- Flexible `dateFormat` (`YYYY-MM-DD`, `DD-MM-YYYY`, etc.) and
  durations in `Xd`/`Xh`/`Xw`/`Xm`/`Xy`.
- `section` groupings for grouping related tasks.

## Plain-Text Gantt

```
Task                     | Mon | Tue | Wed | Thu | Fri | Sat | Sun |
-------------------------|-----|-----|-----|-----|-----|-----|-----|
Design                   | ███ | ███ | ███ |     |     |     |     |
Core implementation      |     |     | ██  | ███ | ███ | ███ |     |
Testing                  |     |     |     |     |     | ██  | ███ |
Documentation            |     |     |     |     |     |     | ███ |
Release                  |     |     |     |     |     |     | ██  |
```

## Reading the plain-text chart

- Columns are days of the week (Mon–Sun).
- `█` marks the days a task is active; `░` marks days it is planned but
  has not started.
- Rows are roughly aligned: tasks that overlap in time should have their
  bars on the same columns.

## Notes

The plain-text chart is a zero-dependency convention — it renders cleanly
in any Markdown viewer and diffs nicely in Git. Use Mermaid when you want
dates, dependencies, and status rendering without generating images.
