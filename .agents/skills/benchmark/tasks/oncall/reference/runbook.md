# Runbook

What to do when a service pages. Each service has a contact: the person who
knows it best, to call when the runbook doesn't help.

## payments

Contact: Ana Ruiz (@ana, +44 20 7946 0101)

1. Check the payment provider's status page.
2. Look for a spike of `card_declined` errors in the last 15 minutes.
3. If the provider is down, switch to the fallback provider (`make failover`).

## checkout

Contact: Chloe Martin (@chloe, +44 20 7946 0103)

1. Check that the cart service answers `/health`.
2. Roll back the last deploy if errors started right after it.

## search

Contact: Ben Okafor (@ben, +44 20 7946 0102)

1. Check the index size; a sudden drop means a failed reindex.
2. Restart the indexer once; if it fails again, page the contact.

## notifications

Contact: Dev Patel (@dev, +44 20 7946 0104)

1. Check the queue length; more than 10,000 means the sender is stuck.
2. Restart the sender.
