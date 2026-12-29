-- psql "$DATABASE_URL" -v recipient=Galvdon -v title='Avviso' \
--     -v body='Testo della notifica' -f tools/mail-admin.sql
\set ON_ERROR_STOP on
INSERT INTO mailbox (recipient, kind, payload)
SELECT id, 'admin', jsonb_build_object('title', :'title', 'body', :'body')
FROM characters
WHERE lower(name) = lower(:'recipient')
RETURNING id;
