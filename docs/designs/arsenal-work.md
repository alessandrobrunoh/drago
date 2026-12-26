# Come si aggiunge un gruppo di armi

Guida per chi scrive un gruppo di [arsenal.md](arsenal.md). Si toglie alla fine.

## Regola prima di tutto

Tutto è originale: nomi, forme, spell, movimenti ed effetti nascono da `arsenal.md` e dallo
stile di questo gioco. Non si cercano né si copiano armi, icone o animazioni di altri giochi.

## Gruppi

| Gruppo | File dei disegni | Armi nuove |
|---|---|---|
| Acciaio | `steel.rs` | `crescent_blade`, `lava_blade`, `log_axe`, `wheel_axe`, `stag_axe` |
| Peso | `weight.rs` | `war_bell`, `anvil`, `banner_spear`, `harpoon` |
| Agguato | `ambush.rs` | `fangs`, `thorn`, `shears`, `bone_bow`, `hunting_harp` |
| Fucina | `forge.rs` | `crossbow`, `nailer`, `bellows`, `brazier`, `lava_lantern` |
| Alba | `dawn.rs` | `frost_staff`, `icicle`, `winter_mirror`, `dawn_chime`, `reliquary` |
| Selva | `wild.rs` | `shadow_staff`, `ash_book`, `raven_perch`, `root_staff`, `hive`, `mushroom_staff` |

Ogni gruppo scrive anche le spell in comune dei suoi rami nuovi e una E per arma.

## Che cosa scrivere

1. **Spell**, un file ciascuna in `crates/content/src/spells/<ramo>/`, con `pub mod` in ordine
   alfabetico. Esempi: `spells/mace`, `spells/fire_staff`. I valori seguono `arsenal.md`. Se la
   scheda non basta c'è `impl Action` con `note`, come in `holy_staff/light.rs`. Stati nuovi
   solo se nessuno di quelli in `statuses/` va bene.
2. **Armi**, un file ciascuna in `crates/content/src/items/weapons/`, con tre tier e `recipe`,
   come `mace.rs`. Le armi dei rami Spade, Mazze, Archi, Fuoco e Sacro usano le Q e le W
   già pubblicate di quel ramo.
3. **Disegni**, solo nel file del gruppo in `tools/atlas/src/arsenal/`: arma in mano, icona
   16×16 dell'arma e icona di ogni spell. Le regole di stile sono in `art/prompts.md`. La
   figura deve riconoscersi dalla sola sagoma e non deve uscire dalla cella: al massimo 34
   pixel dal pugno. Il secondo materiale dell'icona diventa il metallo del tier.
4. **Movimenti**, in `strike` di `crates/client/src/render/sprites/clips.rs`. Quelli nuovi sono
   49..56 dall'alto (4 fotogrammi prima del colpo), 56..62 doppia stoccata (2), 62..68
   balestra (3), 68..75 oggetto scosso (4).
5. **Effetti**: ogni E ha un'immagine o un moto suo, in un file nuovo
   `crates/client/src/render/effects/<gruppo>.rs` chiamato da `show_steps`. Si riusano le
   immagini di `frames` e `Stage`: niente gruppi nuovi nel foglio.
6. **Suoni**: una riga per spell in `spell_sound` di `crates/client/src/audio/hear.rs`, con i
   suoni che esistono già.
7. **Elenchi**: `PUBLISHED` e `CHOSEN` in `crates/content/tests/published.rs`, e la tabella di
   `each_weapon_reaches_the_edge_of_the_body` in `crates/rules/tests/attack.rs`.

Nei file condivisi (`clips.rs`, `hear.rs`, `spells.rs` degli effetti, i test, i `mod.rs`) le righe
di un gruppo stanno insieme, dopo un commento con il suo nome in inglese (`// Steel.`).

## Seconda parte: più spell da scegliere

Le sezioni «Tre Q e cinque W per ramo» e «Cinque spell per ogni pezzo d'armatura» di
`arsenal.md`. Le armi e i loro disegni non cambiano.

* Le spell nuove vanno nella cartella del ramo, o in `helmet`, `armor`, `shoes`. Nelle armi si
  aggiungono in fondo al gruppo giusto. Solo il primo tier elenca le spell.
* Valori: Q con `RHYTHM`, senza mana, 24–36 di danno in tutto. W con 12–18 s, 20–30 mana,
  40–100 di danno, meno se controlla. `arsenal.md` dice il resto.
* Danno e cura che dipendono da qualcosa (distanza, vita, stati, altri bersagli) si scrivono
  con `impl Action` e una `note` in italiano. Guardare che cosa offre `Cast` in
  `definition/action.rs`. Se manca qualcosa di indispensabile, cambiare l'idea della spell
  restando nello stesso concetto, e dirlo alla fine: il motore non si tocca.
* Stati nuovi in fondo a `buffs.rs` o `debuffs.rs`, dopo un commento con il nome del gruppo.
  Servono anche un segno in `STATUSES` di `tools/atlas/src/icons.rs` e un colore, se
  l'elenco del client lo chiede. Accecato (`Blinded`) c'è già. Le altre spell usano prima
  gli stati che esistono.
* Un colpo all'arrivo di uno scatto si scrive con `.after(durata dello scatto)`, come in
  `spear/vault.rs`: l'area segue chi lancia.
* Ogni spell ha la sua icona, il suo suono, il suo movimento se quello di `attack` non basta,
  e un effetto che si riconosce. Una spell che dura deve vedersi finché dura.
* Le armature sono di due gruppi: Sarto (stoffa e cuoio, 15 spell) con `arsenal/tailor.rs` e
  `effects/tailor.rs`, Armaiolo (piastre, 9 spell) con `arsenal/armorer.rs` e
  `effects/armorer.rs`. I file ci sono già, vuoti e collegati: `show` disegna un colpo,
  `lasting` quello che resta sullo schermo finché la spell dura. Le spell che durano vanno
  anche nell'elenco di `effects/tests.rs`.
* I test che usano una spell tolta da un pezzo si adattano insieme al pezzo.
* Aggiungere le `key` a `CHOSEN` in `published.rs` senza toccarne la lunghezza: la conta chi
  unisce. Aggiungere i test di regole per le `Action` nuove in un file
  `crates/rules/tests/spells_<gruppo>.rs`, un caso per ogni `Action`, come in `spells.rs`.

## Che cosa non fare

* Non compilare e non lanciare test: il computer è carico e lo spazio è poco. I controlli si
  fanno una volta sola, alla fine, su tutti i gruppi insieme. Rileggere bene i tipi.
* Non lanciare `tools/atlas` e non toccare `frames.rs` né le immagini.
* Non cambiare `key`, valori o spell che esistono già.
* File solo con gli strumenti di modifica, mai da shell. Commenti e nomi in inglese, testi per
  il giocatore in italiano.
* Un commit locale `feat(content): …` per gruppo, senza push e senza firme di strumenti.
