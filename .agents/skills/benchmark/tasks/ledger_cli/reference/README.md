# ledger

A small command-line tool for my bank statements. Python 3, standard library only.

    python ledger.py summary STATEMENT [--month YYYY-MM] [--json]

prints the total per category for each month, one line per month and category:
`YYYY-MM<TAB>CATEGORY<TAB>TOTAL`, sorted by month, then category. `--month` keeps
one month; `--json` prints the same rows as a JSON array of
`{"month", "category", "total"}`.

It reads two statement formats, told apart by their header line:
`Date,Description,Amount,Category` (dates YYYY-MM-DD, amounts like -1,250.00) and
`Datum;Beschreibung;Betrag;Kategorie` (dates DD.MM.YYYY, amounts like -1.250,00).
All statement parsing is in `statements.py`.

Exit codes: 0 done, 1 the file can't be read, 2 wrong usage, 3 not a valid
statement (the error names the line).
