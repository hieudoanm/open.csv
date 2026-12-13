# open-csv-cli

The `open-csv` binary — thin clap layer over `open-csv-core`.

```text
open-csv csv inspect|head|stats|query|to-sqlite <file> [opts]
open-csv sqlite tables|schema|query|exec|import|export <db> [args]
```

Errors print as `open-csv: <message>` on stderr, exit code 1.
