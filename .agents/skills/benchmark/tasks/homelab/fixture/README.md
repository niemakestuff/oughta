# homelab

The configuration and scripts for our team's servers: which hosts we run, the cron jobs on each,
the reverse proxy's sites and certificates, and the database backups.

- `inventory.yaml`: every host, its role and its ssh address
- `cron/HOST.cron`: the jobs installed on each host as `/etc/cron.d/homelab`
- `nginx/`: the reverse proxy on gw1, `nginx.conf` and one file per site in `nginx/sites/`
- `certs/`: the sites' TLS certificates (public parts only; the keys stay on gw1)
- `backup/`: `backup.sh` runs on the db hosts every night, `backup.py` makes and prunes the
  archives, `restore.py` restores one
- `testdata/sample/`: a small data set for trying out the backup scripts
- `docs/runbook.md`: how it all works, and what we promise
- `docs/restore-drills.md`: the log of our quarterly restore drills

The repository is checked out on every host as `/srv/homelab`. The hosts are reachable only
from the office network, over ssh.

## Tests

    python -m unittest discover -s tests

Python 3.9 or later, standard library only.
