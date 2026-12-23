# Spec format

The spec is every `*.yaml` file under `oughts/`, read as a tree of oughts.

## Files and directories

- Every `*.yaml` file is an ought. Its name is the file name without `.yaml`.
- Every directory under `oughts/` is an abstract ought. Its name is the directory name, its intent is empty, it's never WIP, and its children are the files and directories inside it. It has no fields you can write.
- The `oughts/` root is not an ought. An empty or missing `oughts/` is a valid, empty spec. Links are followed. A link whose target is gone is an error (E0104) when it's `oughts/` itself or named like an ought or a folder of them (`NAME`, `NAME.yaml`, `NAME.yml`); any other, such as the `.#NAME` mark Emacs makes while editing, is skipped. A link that git checked out as a plain file (with `core.symlinks` off) is an error (E0315): `oughts` itself, or a file named like an ought or a folder of them, whose whole content is one line with no line break, naming a path that exists from the file's folder.
- A `*.yml` file, or one ending in `.yaml` or `.yml` in other capitals (`a.YAML`, `a.Yml`), is an error: rename it to `.yaml`. Other files (a README, for example) are ignored, except a symbolic link that git checked out as a plain file (E0315). Directories with neither are ignored.
- Spec files may use any line endings.
- An empty YAML file is an error, and so is one that isn't UTF-8 text (it may start with a byte order mark), and one with merge-conflict markers: a line starting `<<<<<<<`, `=======` or `>>>>>>>`.

## Oughts in a file

A file's top level is a map, and so is every ought inside it. Each key is either one of the three fields or a child ought, whose value must be a map.

| Key | Type | Concrete ought | Abstract ought |
|---|---|---|---|
| `intent` | non-empty string | required | required (directories have none) |
| `checked` | non-empty string | required | must be absent |
| `wip` | `true` or `false` | optional | optional |

- An ought with `checked` is concrete: it has no children.
- An ought without `checked` is abstract: it has at least one child, unless it's WIP (its own `wip: true` or an ancestor's).
- A key that's neither a field nor a map is an error: `chekced: always` is rejected.
- A key repeated in one map is an error.
- `checked: always` means the ought is read on every run and its rig has no cue. It must be written `always`, in lowercase; whitespace around it doesn't matter.

```yaml
# oughts/app/behavior.yaml
intent: The app behaves as its users and the business expect.

api_unit_tests:
  intent: All native tests in services/api pass.
  checked: always

billing:
  intent: Customers are charged and refunded correctly.

  refund_window:
    intent: Orders can be refunded within 30 days of delivery, and not after.
    checked: whenever billing code changes

  export_csv:
    intent: Users can export their order history as CSV, with one row per order item.
    checked: whenever the export code changes
    wip: true
```

## Names

- Names match `[a-z0-9_]+`.
- Names are unique across the whole spec: keys, files and directories. A duplicate is an error naming both locations. A `machines/` directory next to a `machines.yaml` is a duplicate.
- Not allowed as names: `con`, `prn`, `aux`, `nul`, `com1`–`com9`, `lpt1`–`lpt9` (every name becomes a rig folder), `intent`, `checked`, `wip` as file or directory names, `null` (YAML reads it as no value, so it can't be a key in the spec or the lock), and names longer than 255 characters (no file system allows a longer folder name).
- An ought's identity is its name, never its path.

## Normalization

`intent` and `checked` are hashed after trimming and collapsing internal whitespace, so reformatting prose (folded scalars, line breaks, spaces) doesn't change their hashes. `wip` isn't hashed.

## WIP

`wip: true` on an ought makes it and everything under it WIP. A WIP ought is never read and gets no lock entry.

## Order

Output lists directories and files in path order, and children in file order.
