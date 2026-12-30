# Arsenale

* **Autore:** Alessandro Bruno
* **Data:** 2026-12-26
* **Stato:** superato. Nel gioco restano solo le sei armi runiche: quelle descritte qui e le
  loro spell sono state tolte, e la migrazione `0017` converte quelle già salvate

## La scelta

Dodici rami da tre armi. Le armi di un ramo hanno in comune le spell Q e W; la E è solo
di quell'arma. Nomi, forme, spell e movimenti sono inventati per Drago di Cenere: un'arma
nuova non riprende quelle di altri giochi.

Restano come sono le sei armi già pubblicate, con le loro `key` e le loro spell. Ogni arma
nuova ha tre tier, una ricetta e un'icona per tier.

## Rami

| Ramo | Armi (`key`) | Ruolo |
|---|---|---|
| Spade | Spada (`sword`), Lama mezzaluna (`crescent_blade`), Spadone di lava (`lava_blade`) | Danno da vicino |
| Asce | Ascia dei tronchi (`log_axe`), Ascia a ruota (`wheel_axe`), Ascia del cervo (`stag_axe`) | Danno che dura |
| Mazze | Mazza (`mace`), Campana di guerra (`war_bell`), Incudine (`anvil`) | Controllo |
| Lance | Lancia del drago (`dragon_spear`), Lancia dell'alfiere (`banner_spear`), Arpione (`harpoon`) | Distanza media |
| Pugnali | Zanne (`fangs`), Spina (`thorn`), Forbici (`shears`) | Agguato |
| Archi | Arco (`bow`), Arco d'osso (`bone_bow`), Arpa da caccia (`hunting_harp`) | Danno da lontano |
| Balestre | Balestra (`crossbow`), Sputachiodi (`nailer`), Mantice (`bellows`) | Colpi pesanti da lontano |
| Fuoco | Bastone di fuoco (`fire_staff`), Braciere (`brazier`), Lanterna di lava (`lava_lantern`) | Aree |
| Gelo | Bastone di gelo (`frost_staff`), Stalattite (`icicle`), Specchio d'inverno (`winter_mirror`) | Rallentare |
| Sacro | Bastone sacro (`holy_staff`), Campanella dell'alba (`dawn_chime`), Reliquiario (`reliquary`) | Cura |
| Ombra | Bastone d'ombra (`shadow_staff`), Libro delle ceneri (`ash_book`), Trespolo dei corvi (`raven_perch`) | Indebolire |
| Natura | Bastone di radici (`root_staff`), Alveare (`hive`), Fungaia (`mushroom_staff`) | Cura nel tempo |

## Spell in comune dei rami nuovi

I rami già presenti tengono le loro. Le Lance nuove non usano le spell del drago.

| Ramo | Q | W |
|---|---|---|
| Asce | Scheggia (`splinter`): cono, Ferita aperta. Tacca (`notch`): un nemico, Difesa spezzata | Tronco (`rolling_log`): linea che spinge. Linfa (`sap`): cerchio, cura chi colpisce |
| Lance | Punta (`spear_tip`): linea stretta. Asta (`shaft_sweep`): cono che sbilancia | Salto con l'asta (`vault`): scatto. Picchetto (`picket`): muro che blocca i piedi |
| Pugnali | Puntura (`prick`): un nemico. Doppio taglio (`twin_cut`): due colpi in cono | Passo di fumo (`smoke_step`): balzo. Polvere negli occhi (`dust_throw`): cono, Silenzio |
| Balestre | Dardo (`quarrel`): proiettile. Dardo uncinato (`barbed_quarrel`): rallenta | Rinculo (`recoil`): cono che respinge. Tagliola (`snare`): cerchio a terra, Radici |
| Gelo | Scheggia di ghiaccio (`ice_shard`): proiettile, Gelato. Brina (`rime`): cerchio a terra | Lastra (`ice_sheet`): linea che blocca i piedi. Fiato d'inverno (`winter_breath`): cono canalizzato |
| Ombra | Tizzone nero (`black_ember`): proiettile. Macchia (`stain`): cerchio a terra, Indebolito | Malocchio (`evil_eye`): un nemico, Maledetto. Vuoto (`hollow`): cerchio che attira |
| Natura | Germoglio (`sprout`): cura un alleato. Spora (`spore`): proiettile | Radura (`glade`): cerchio che cura a ogni battito. Rovi (`brambles`): muro, Radici |

## Tre Q e cinque W per ramo

Ogni arma fa scegliere fra almeno tre Q e cinque W. Alle spell già scritte si aggiungono
queste, uguali per le tre armi del ramo, in fondo al loro gruppo. Ognuna è un'idea diversa:
se due si somigliano nel gioco, si cambia la più nuova.

| Ramo | Q nuova | W nuove |
|---|---|---|
| Spade | Rimando (`riposte`): cono 2,5, danno 58; se colpisce dà a te uno Scudo da 20 per 1,5 s | Assalto (`onslaught`): scatto di 4 sul primo nemico, danno 125 e Ferita aperta. Guardia incrociata (`crossed_guard`): 2,5 s in guardia, metà dei danni torna a chi li fa e nessuno ti sposta. Lama lanciata (`thrown_blade`): proiettile lento che attraversa, a 7 |
| Asce | Ceppo (`stump`): cerchio 2,2 attorno a te, danno 60 | Corteccia (`bark`): Scudo di 45, più 25 per ogni nemico entro 3, fino a 145. Taglio basso (`low_cut`): cono 2,75, danno 95 e Radici per 1,2 s. Febbre del bosco (`wood_fever`): per 6 s fai +30% di danni e ne prendi +15% |
| Mazze | Ammaccatura (`dent`): un nemico, danno 48 e Difesa spezzata per 1,5 s | Terra rotta (`broken_ground`): cerchio a terra 2,5, cinque battiti che feriscono e rallentano. Voce di ferro (`iron_voice`): gli alleati entro 5 hanno +30% alle difese per 5 s. Rimbalzo (`rebound`): un nemico, danno 115, poi il colpo salta su altri due nemici entro 4 con metà danno |
| Lance | Doppia punta (`double_tip`): due stoccate in linea, corta e poi lunga, 36 e 40 | Giavellotto (`javelin`): proiettile fino a 10, danno 95 e fino a +95 quanto più è lontano chi colpisce. Cerchio di lance (`spear_ring`): cerchio 2,5 attorno a te che caccia fuori i nemici. Infilzata (`skewer`): linea 4,5, danno 115, tira di 2 e lascia Ferita aperta |
| Pugnali | Goccia (`drip`): un nemico, danno 38 e Sanguinante, fino a 3 volte | Ventaglio (`knife_fan`): cinque coltelli a 6. Comparsa (`emerge`): sparisci e ricompari 4 caselle più in là, danno 130 nel cerchio 1,8 dove arrivi. Fiala acida (`acid_vial`): cerchio a terra 2, sei battiti e Difesa spezzata |
| Archi | Freccia pesante (`heavy_arrow`): danno 70 e spinge di 0,8 | Freccia laccio (`tether_arrow`): proiettile, danno 100 e Radici per 1,2 s. Passo del cacciatore (`hunter_step`): scatto di 3,5, poi Rapido per 2 s |
| Balestre | Doppio scatto (`double_latch`): due dardi con un angolo stretto, 70 ciascuno; lo stesso nemico ne prende uno solo | Dardo razzo (`flare_bolt`): danno 90 e Scoperto per 5 s. Pavese (`pavise`): scudo piantato nella direzione in cui miri, largo 4; chi ci sta dietro è Protetto per 4 s. Non ferma i proiettili. Olio bollente (`hot_oil`): cono 4, danno 75, Rallentato e Bruciatura |
| Fuoco | Favilla (`spark`): un nemico entro 7, danno 52; 30 in più se sta già bruciando | Manto di brace (`ember_mantle`): per 3 s il cerchio 2,2 attorno a te brucia chi si avvicina, anche mentre cammini. Vampata (`flare_up`): danno 10 a tutti entro 7, e 60 per ogni Bruciatura a chi sta bruciando. Salto di fiamma (`fire_leap`): sparisci di 4,5 e arrivi in un cerchio di fuoco |
| Gelo | Palla di neve (`snowball`): proiettile, danno 54; 26 in più se è Gelato | Bozzolo (`ice_cocoon`): un alleato entro 7, Scudo da 105. Frantuma (`shatter`): un nemico entro 6, danno 130; se è Gelato lo stordisce per 1 s. Nevicata (`snowfall`): cerchio a terra 3, sei battiti che gelano |
| Sacro | Raggio (`ray`): linea 7, ferisce i nemici di 55 e cura gli alleati di 14 | Catena di luce (`light_chain`): cura un alleato di 50, poi salta su altri due con metà cura. Abbaglio (`dazzle`): cono 4,5, danno 65 e Accecato per 3 s. Penitenza (`penance`): un nemico, danno 120, e cura di 45 l'alleato ferito più vicino a te |
| Ombra | Sanguisuga (`leech`): un nemico entro 6, danno 50, ti cura di 11 | Nebbia nera (`black_mist`): cerchio a terra 2,8, sei battiti da 15, mette in Silenzio per 2 s chi può parlare, così non consuma in un attimo la resistenza. Furto (`theft`): un nemico, danno 85, toglie i suoi buff e ti dà uno Scudo da 70. Catena d'ombra (`shade_chain`): un nemico entro 7, Radici per 1,5 s, e il danno continua per 3 s |
| Natura | Frusta di liana (`vine_whip`): linea 5, danno 72 | Linfa viva (`living_sap`): un alleato entro 8, cura per 6 s e cammina più veloce. Soffione (`dandelion`): attorno a te spinge via i nemici e dà In scia agli alleati. Muschio (`moss`): cerchio a terra 3, purifica gli alleati e li rende Protetti per 3 s |

La Lancia del drago tiene Artiglio e Scaglie come prime. Aggiunge fra le Q `spear_tip` e
`double_tip`, fra le W `vault`, `javelin`, `spear_ring` e `skewer`.

Stati nuovi: Sanguinante (danno fisico nel tempo, tre volte), Accecato (-40% ai danni
fatti), Febbre, Guardia, Voce di ferro. Per le armature: Mente accesa, Lucido, Richiamato,
Crisalide, Fodera di rune, Visiera calata.

## Cinque spell per ogni pezzo d'armatura

Ogni pezzo ha cinque spell e nessuna compare in un altro pezzo. In corsivo quelle che ci
sono già. Costano da 10 a 30 mana, con 12–40 secondi di attesa, quasi tutte istantanee.

| Pezzo | Spell |
|---|---|
| Cappuccio di stoffa (`cloth_hood`), la mente | *Purezza*. *Ispirazione*. *Scudo arcano*. Mente accesa (`kindled_mind`): per 6 s cure e danni +20%. Filo di vita (`life_thread`): cura di 98 l'alleato più ferito entro 8, senza mirare, e di 8 gli altri |
| Elmo di cuoio (`leather_helmet`), la caccia | *Grido di guerra*. *Purificazione*, ora anche immune al controllo per 1,5 s. Preda (`quarry`): un nemico entro 10 prende +20% di danni per 6 s. Sangue freddo (`cold_blood`): sopra metà vita dà velocità di attacco e cura di 15, sotto metà cura di 105. Fischio (`whistle`): un alleato entro 10 è Rapido per 3 s e niente lo rallenta |
| Elmo di piastre (`plate_helmet`), il comando | *Provocazione*. *Ruggito*. Testata (`headbutt`): un nemico entro 2, danno 65 e Stordito per 0,8 s. Visiera calata (`lowered_visor`): per 3 s niente ti stordisce o zittisce, ma cammini più piano. Adunata (`rally`): Scudo agli alleati entro 6, da 30 per ogni alleato presente, fino a 120 |
| Tunica di stoffa (`cloth_robe`), proteggere | *Rigenerazione*. *Barriera*. *Cerchio di protezione*. Crisalide (`chrysalis`): 2,5 s fermo e chiuso, prendi -75% di danni, il massimo che le regole danno, e recuperi vita. Fodera di rune (`rune_lining`): per 4 s difesa magica +80%, e ogni battito ridà mana |
| Giacca di cuoio (`leather_jacket`), rischiare | *Sete di sangue*. *Adrenalina*. Toppa (`patch_up`): cura 45, fino a 165 quanto più sei ferito. Chiodi sparsi (`caltrops`): cerchio a terra 2,5 per 5 s, ferisce e rallenta chi lo attraversa. Fumogeno (`smoke_screen`): cerchio 3 che ti segue, per 4 s i nemici che ci stanno dentro sono Accecati |
| Corazza di piastre (`plate_armor`), prendere colpi | *Pelle di pietra*. *Spine*. Calamita (`lodestone`): tira a te i nemici entro 5. Scoppio di piastre (`plate_burst`): cerchio 3, danno 180, ma per 4 s hai meno difese. Scudo umano (`bulwark`): un alleato entro 7, o tu, prende -40% di danni per 4 s |
| Sandali di stoffa (`cloth_sandals`), leggerezza | *Passo di luce*. *Scia*. Folata (`gust`): spinge via di 3 i nemici entro 3. Rugiada (`dew_trail`): per 4 s cura chi ti sta accanto mentre cammini. Scintille (`static_steps`): per 3 s dai una scossa ogni mezzo secondo ai nemici entro 1,8 |
| Stivali di cuoio (`leather_boots`), sfuggire | *Scatto*. *Capriola*. *Campo di gelo*. Sgambetto (`trip`): un nemico entro 2,5 resta con le Radici per 1,2 s. Sulle tracce (`on_the_trail`): se entro 12 c'è un nemico sotto metà vita sei Rapido per 6 s, altrimenti per 2 |
| Stivali di piastre (`plate_boots`), farsi largo | *Carica*. *Passo pesante*. Salto sismico (`quake_leap`): balzo di 4, chi è dove atterri è Sbilanciato e prende 80. Solco (`furrow`): linea 6 che per 3 s rallenta chi la calpesta. Piantato (`planted`): 2 s fermo, uno Scudo che cresce a ogni battito e nessuno ti sposta |

Scudo arcano, Cerchio di protezione e Scatto escono dagli altri pezzi che li avevano. Chi
li aveva scelti trova la prima spell del pezzo.

### Le difese degli ingaggi

Perché in 20 contro 20 un ingaggio non uccida subito, quattro spell si aggiungono a quelle
dei pezzi e c'è un elmo nuovo. Le interruttore restano accese per un tempo, poi parte la
ricarica; vale anche per *Alone runico* (10 s).

| Pezzo | Spell | Che cosa fa |
|---|---|---|
| Elmo di piastre | Aura opprimente (`daunting_aura`) | Interruttore, 6 s. Entro 3,5 da te, i nemici infliggono il 50% di danni in meno. Due aure non si sommano |
| Corazza di piastre | Terreno consacrato (`hallowed_ground`) | Cerchio 3,5 che resta dove l'hai messo, 6 s: difese +50% |
| Stivali di piastre | Falange (`phalanx`) | Canalizzata 5 s, ti puoi muovere. Entro 3,5: difese +30%, una volta per chi la lancia, al massimo 3 |
| Pastorale | Santuario runico (`runic_sanctuary`) | Cerchio 3 a terra entro 7, 5 s, al massimo 10 alleati: niente stordimenti, spinte o trascinamenti, difese +10% |
| Elmo di ghiaccio (`ice_helmet`) | Blocco di ghiaccio (`ice_block`) | Canalizzata 4 s: immune a tutto, da alleati e nemici, ma fermo e senza poter fare nulla |

## Spell E

| Arma | Spell | Che cosa fa |
|---|---|---|
| `crescent_blade` | Marea di luna (`moon_tide`) | Tre fendenti in cono, sempre più lunghi |
| `lava_blade` | Colata (`lava_flow`) | Linea di lava: danno e Bruciatura per 3 secondi |
| `log_axe` | Abbattere (`fell`) | Colpo lento in linea, stordisce |
| `wheel_axe` | Macina (`millstone`) | Gira camminando, colpi ripetuti in cerchio |
| `stag_axe` | Carica del cervo (`stag_rush`) | Scatto che travolge il primo nemico e lo spinge |
| `war_bell` | Rintocco (`toll`) | Tre onde dal centro: rallenta, zittisce, stordisce |
| `anvil` | Forgiatura (`forging`) | Cerchio che danneggia i nemici e dà Pietra agli alleati |
| `banner_spear` | Stendardo (`standard`) | Pianta la bandiera: Furia agli alleati nel cerchio |
| `harpoon` | Pesca grossa (`big_catch`) | Proiettile che attraversa e tira a sé |
| `fangs` | Morso doppio (`double_bite`) | Un nemico, due colpi, cura chi attacca |
| `thorn` | Spina nel fianco (`side_thorn`) | Più danno contro chi ha poca salute |
| `shears` | Taglio netto (`clean_cut`) | Cono, toglie i buff |
| `bone_bow` | Costola (`rib_shot`) | Cinque frecce a ventaglio |
| `hunting_harp` | Accordo (`chord`) | Tre onde in cono, l'ultima addormenta le gambe con Radici |
| `crossbow` | Dardo da assedio (`siege_quarrel`) | Proiettile lento e pesante che attraversa |
| `nailer` | Raffica di chiodi (`nail_storm`) | Cono canalizzato camminando piano |
| `bellows` | Soffio di fucina (`forge_gust`) | Cono che spinge lontano e brucia |
| `brazier` | Pioggia di tizzoni (`ember_shower`) | Cerchio a terra, otto battiti |
| `lava_lantern` | Lanterna rotta (`broken_lantern`) | Cerchio che scoppia due volte |
| `frost_staff` | Valanga (`avalanche`) | Linea larga che spinge e gela |
| `icicle` | Guglia (`spire`) | Cerchio stretto e lento a cadere, stordisce |
| `winter_mirror` | Riflesso (`reflection`) | Scudo e Spine agli alleati vicini |
| `dawn_chime` | Primo canto (`first_song`) | Cura a battiti intorno a chi suona |
| `reliquary` | Voto (`vow`) | Un alleato: cura forte, purifica, Protetto |
| `shadow_staff` | Eclisse (`eclipse`) | Cerchio che si stringe in tre battiti |
| `ash_book` | Pagina strappata (`torn_page`) | Un nemico: Atterrito e Silenzio |
| `raven_perch` | Stormo (`flock`) | Sette corvi a ventaglio |
| `root_staff` | Quercia (`great_oak`) | Cerchio: Radici ai nemici, cura agli alleati |
| `hive` | Sciame (`swarm`) | Cerchio che segue chi lancia, danno e rallentamento |
| `mushroom_staff` | Cerchio di funghi (`fairy_ring`) | Cerchio a terra: cura ora, scoppia sui nemici dopo |

## Valori di partenza

| Gruppo | Attesa | Mana | Danno totale |
|---|---|---|---|
| Q | `RHYTHM` | 0 | 48–85 |
| W | 12–16 s | 25 | 65–190 |
| E | 28–45 s | 50 | 230–650 |

Più controllo vuol dire meno danno. Uno stordimento dura al massimo 1,8 secondi.

La misura è quella di [combattimento.md](combattimento.md): una Q toglie il 6-10% della
vita, una W circa il 20%, una E fino al 60-70%. `crates/rules/tests/balance.rs` fa
combattere contro la spada un'arma alla volta, di quelle che feriscono: ogni duello deve
durare fra 5 e 25 secondi.

## Movimenti

Ai 49 fotogrammi di ogni direzione se ne aggiungono 26, solo per chi va a piedi:

| Intervallo | Movimento | Chi lo usa |
|---|---|---|
| 49–55 | Colpo dall'alto a due mani, impatto a 53 | Asce, Incudine, Spadone |
| 56–61 | Due stoccate alternate, impatti a 58 e 60 | Pugnali |
| 62–67 | Balestra alla spalla, tiro a 65 con rinculo | Balestre |
| 68–74 | Oggetto alzato e scosso, impatto a 72 | Campane, Libro, Specchio, Lanterna, Alveare |

I nemici ripetono il primo fotogramma, che il foglio conserva una volta sola. A cavallo
valgono i movimenti di oggi.

## Disegno

* Le armi in mano hanno un foglio loro, `weapons.png`.
* `Look` guadagna `Leaf`, verde, per il ramo Natura.
* Ogni E ha un effetto proprio e non soltanto scintille di un altro colore.
* La scheda di un oggetto mostra le spell come icone: con cinque o sei in una riga i nomi
  non ci stanno. Nome e descrizione sono di quella sotto il puntatore.
