# Storico di combattimento e posta

Lo storico del profilo registra le morti da quando è attiva la migrazione
`0016_combat_history`. Non conta gli atterramenti seguiti da una ripresa.
Per ogni morte conserva una copia dell'equipaggiamento e delle spell scelte
prima che l'inventario possa cambiare. Il gioco non assegna fama alle
uccisioni PvP, quindi il relativo valore registrato è zero.

`POST /api/v1/combat-history` accetta gli stessi campi di modulo del login
(`name`, `password`). Restituisce in JSON i conteggi del personaggio
autenticato e gli ultimi 25 scontri. Usa HTTPS fuori da localhost.

La posta mostra le ultime 50 notifiche del personaggio. Le notifiche di
acquisto e vendita vengono salvate con lo scambio, anche se il
destinatario non è collegato. Leggere una notifica aggiorna solo la posta
del destinatario.

Per inviare un avviso amministrativo, usa `tools/mail-admin.sql` con una
connessione autorizzata al database. Il client non espone un comando
pubblico per inviare avvisi amministrativi.
