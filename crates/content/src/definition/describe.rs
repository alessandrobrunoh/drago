//! Text for the player, built from the same data that runs the spells.

use super::{
    AttackDef, Control, Delivery, DodgeDirection, Dose, Effect, EffectKind, Escalation, Motion,
    School, Shape, Side, SpellDef, StatusDef, Targeting, Trigger, Walk,
};

impl School {
    pub fn name(self) -> &'static str {
        match self {
            Self::Physical => "fisici",
            Self::Magic => "magici",
        }
    }
}

impl Control {
    pub fn name(self) -> &'static str {
        match self {
            Self::Stun => "stordimento",
            Self::Root => "radici",
            Self::Silence => "silenzio",
            Self::Shove => "spinte",
            Self::Slow => "rallentamenti",
            Self::Taunt => "provocazione",
        }
    }
}

impl AttackDef {
    pub fn describe(&self) -> String {
        format!(
            "{} danni {} ogni {} s, a {} caselle",
            number(self.damage),
            self.school.name(),
            number(self.every),
            number(self.range)
        )
    }
}

impl SpellDef {
    pub fn describe(&self) -> String {
        let mut lines = vec![self.describe_aim()];
        lines.extend(self.motion.map(|motion| match motion {
            Motion::Dash { distance, .. } => {
                format!("Avanzi di {} caselle", number(distance))
            }
            Motion::Blink { distance } => {
                format!("Ti sposti all'istante di {} caselle", number(distance))
            }
            Motion::Dodge {
                distance,
                direction: DodgeDirection::BackOrSide,
            } => format!(
                "Schivi all'indietro o di lato di {} caselle",
                number(distance)
            ),
            Motion::Dodge {
                distance,
                direction: DodgeDirection::Back,
            } => format!("Salti indietro di {} caselle", number(distance)),
        }));
        // Who both hurts and heals must say which is for whom.
        let is_mixed = [Side::Hostile, Side::Allied].into_iter().all(|side| {
            self.effects()
                .any(|effect| effect.side == side && !effect.on_caster)
        });
        // Identical steps are told once, with their count.
        let mut index = 0;
        while index < self.steps.len() {
            let step = &self.steps[index];
            let count = self.steps[index..]
                .iter()
                .take_while(|other| other.effects == step.effects)
                .count();
            // The first area is told with the aim, the others before what they do.
            let place = match step.shape {
                Shape::Circle { radius } if step.shape != self.steps[0].shape => {
                    format!("Entro {} caselle, ", number(radius))
                }
                _ => String::new(),
            };
            for effect in step.effects {
                let text = describe_effect(effect, self.school, count, is_mixed);
                lines.push(format!("{place}{text}"));
            }
            index += count;
        }
        if let Trigger::FirstEligible { side, timeout } = self.trigger {
            let who = match side {
                Side::Hostile => "nemico",
                Side::Allied => "alleato",
            };
            lines.push(format!(
                "Resta nascosta fino a {} s, scatta sul primo {who}",
                number(timeout)
            ));
        }
        if let Some(trail) = self.trail {
            // Told for each second, not for each pulse.
            let per_second = if trail.every > 0.0 {
                1.0 / trail.every
            } else {
                1.0
            };
            let effects: Vec<_> = trail
                .effects
                .iter()
                .map(|effect| match effect.kind {
                    EffectKind::Damage(amount) => format!(
                        "{} danni {} al secondo",
                        number(amount * per_second),
                        self.school.map_or("", School::name)
                    ),
                    EffectKind::Heal(amount) => {
                        format!("cura {} al secondo", number(amount * per_second))
                    }
                    _ => describe_effect(effect, self.school, 1, false),
                })
                .collect();
            lines.push(format!(
                "Scia per {} s: {}",
                number(trail.duration),
                effects.join(", ")
            ));
        }
        match self.escalation {
            Some(Escalation::Area {
                starts_at,
                per_target,
                max_bonus,
            }) => lines.push(format!(
                "+{:.0}% per persona dalla {starts_at}ª, fino a +{:.0}%",
                per_target * 100.0,
                max_bonus * 100.0
            )),
            Some(Escalation::Ordered {
                multipliers,
                default_multiplier,
            }) => {
                let mut parts: Vec<_> = multipliers
                    .iter()
                    .zip(["primo", "secondo", "terzo", "quarto"])
                    .filter(|(multiplier, _)| **multiplier != 1.0)
                    .map(|(multiplier, order)| {
                        format!("{:+.0}% al {order}", (multiplier - 1.0) * 100.0)
                    })
                    .collect();
                if default_multiplier != 1.0 {
                    parts.push(format!(
                        "{:+.0}% dal {}° in poi",
                        (default_multiplier - 1.0) * 100.0,
                        multipliers.len() + 1
                    ));
                }
                lines.push(format!("In ordine di colpo: {}", parts.join(", ")));
            }
            None => {}
        }
        if self.max_targets == 1 {
            lines.push("Massimo 1 bersaglio".to_owned());
        } else if self.max_targets > 1 {
            lines.push(format!("Massimo {} bersagli", self.max_targets));
        }
        if let Some(recast) = self.recast {
            lines.push(format!(
                "Fino a {} rilanci entro {} s",
                recast.count,
                number(recast.within)
            ));
        }
        if let Some(toggle) = self.toggle {
            lines.push(format!(
                "Resta accesa al massimo {} s: consuma {} mana al secondo",
                number(toggle.duration),
                number(toggle.mana_per_second)
            ));
        }
        if self.area_duration > 0.0 {
            lines.push(format!("Area attiva per {} s", number(self.area_duration)));
        }
        if self.threat > 0.0 {
            let threat = number(self.threat);
            lines.push(format!("+{threat} minaccia a ogni nemico colpito"));
        }
        lines.extend(self.note.map(str::to_owned));
        lines.extend(self.describe_channel());
        if !self.even_while.is_empty() {
            let names: Vec<_> = self
                .even_while
                .iter()
                .map(|control| control.name())
                .collect();
            lines.push(format!("Si lancia anche sotto {}", names.join(" e ")));
        }
        if self.mana > 0.0 {
            lines.push(format!("Costa {} mana", number(self.mana)));
        }
        let cast = if self.is_instant() {
            "istantanea".to_owned()
        } else {
            format!("lancio {} s", number(self.cast_time))
        };
        let since = if self.toggle.is_some() {
            " da quando si spegne"
        } else {
            ""
        };
        lines.push(format!(
            "Ricarica {} s{since}, {cast}",
            number(self.cooldown)
        ));
        lines.join("\n")
    }

    fn describe_aim(&self) -> String {
        let shape = self.steps.first().map_or(Shape::Unit, |step| step.shape);
        let area = match shape {
            Shape::Unit => String::new(),
            Shape::Contact => ", il primo nemico che tocchi".to_owned(),
            Shape::Path { length, width } => format!(
                ", striscia di {} lunga e {} larga lungo lo scatto",
                number(length),
                number(width)
            ),
            Shape::Circle { radius } => format!(", cerchio di raggio {}", number(radius)),
            Shape::Cone { length, angle } => {
                format!(", cono di {} gradi lungo {}", number(angle), number(length))
            }
            Shape::Line { length, width } => {
                format!(", linea lunga {} e larga {}", number(length), number(width))
            }
            Shape::Wall { length, .. } => format!(", muro largo {}", number(length)),
        };
        let aim = match self.targeting {
            Targeting::Caster if matches!(self.delivery, Delivery::Wave { .. }) => format!(
                "Un'onda attorno a te, fino a {}: chi sta dietro un riparo è salvo",
                number(self.range)
            ),
            // An area around the caster takes its allies too.
            Targeting::Caster if self.anchored => "Dove ti trovi, e lì resta".to_owned(),
            Targeting::Caster if shape != Shape::Unit => "Attorno a te".to_owned(),
            Targeting::Caster => "Su di te".to_owned(),
            Targeting::Unit(Side::Allied) => {
                format!("Un alleato entro {}, oppure tu", number(self.range))
            }
            Targeting::Unit(Side::Hostile) => format!("Un nemico entro {}", number(self.range)),
            Targeting::Ground => format!("Un punto entro {}", number(self.range)),
            Targeting::TwoPoints => format!(
                "Un punto entro {} e un secondo punto per la direzione",
                number(self.range)
            ),
            Targeting::Direction => match self.delivery {
                Delivery::Area | Delivery::Wave { .. } => "In una direzione".to_owned(),
                Delivery::Projectile { count, pierces, .. } => {
                    let what = match (count, pierces) {
                        (1, false) => "Un proiettile che si ferma sul primo".to_owned(),
                        (1, true) => "Un proiettile che attraversa tutti".to_owned(),
                        (count, _) => format!("{count} proiettili a ventaglio"),
                    };
                    format!("{what}, fino a {}", number(self.range))
                }
            },
        };
        aim + &area
    }

    /// How long it must be held, what ends it, and how one can move meanwhile.
    fn describe_channel(&self) -> Option<String> {
        let mut parts = Vec::new();
        if self.held {
            parts.push(format!(
                "Finché tieni premuto, al massimo {} s",
                number(self.channel)
            ));
        } else if self.is_channelled() {
            parts.push(format!("Canalizzata per {} s", number(self.channel)));
        }
        if !self.interruptible {
            parts.push("non si può interrompere".to_owned());
        }
        if !self.is_effortless() && self.motion.is_none() {
            match self.walk() {
                // The rule for almost every spell: not worth a line.
                Walk::Still if parts.is_empty() => {}
                Walk::Still => parts.push("resti fermo".to_owned()),
                Walk::Slowed(share) => {
                    parts.push(format!("cammini più piano del {:.0}%", share * 100.0));
                }
                Walk::Free => parts.push("puoi camminare".to_owned()),
            }
        }
        (!parts.is_empty()).then(|| {
            let text = parts.join(", ");
            let mut letters = text.chars();
            letters
                .next()
                .map(|first| first.to_uppercase().chain(letters).collect())
                .unwrap_or_default()
        })
    }
}

fn describe_effect(
    effect: &Effect,
    school: Option<School>,
    count: usize,
    is_mixed: bool,
) -> String {
    let times = if count > 1 {
        format!("{count} volte ")
    } else {
        String::new()
    };
    let text = match effect.kind {
        EffectKind::Damage(amount) => {
            let school = school.map_or("", School::name);
            let whom = if is_mixed { " ai nemici" } else { "" };
            format!("{times}{} danni {school}{whom}", number(amount))
        }
        EffectKind::ConditionalDamage { amount, status } => {
            let who = if status == crate::StatusId::Burning {
                "sta già bruciando".to_owned()
            } else {
                format!("ha {}", status.def().name)
            };
            format!("{times}{} danni in più a chi {who}", number(amount))
        }
        EffectKind::Heal(amount) if is_mixed => {
            format!("{times}cura gli alleati di {}", number(amount))
        }
        EffectKind::Heal(amount) => format!("{times}cura {}", number(amount)),
        EffectKind::HealCaster(amount) => format!("Cura te di {}", number(amount)),
        EffectKind::RestoreMana(amount) => format!("{times}ridà {} mana", number(amount)),
        EffectKind::ApplyAfterHits { dose, hits, within } => format!(
            "Dopo {hits} colpi in {} s: {}",
            number(within),
            describe_dose(&dose)
        ),
        EffectKind::ApplyOnRecast { dose, cast } => {
            format!("Al rilancio {cast}: {}", describe_dose(&dose))
        }
        EffectKind::ShieldPerTarget { amount, duration } => format!(
            "Scudo di {} per nemico colpito, {} s",
            number(amount),
            number(duration)
        ),
        EffectKind::Cleanse => "Rimuove i debuff".to_owned(),
        EffectKind::CleanseOne => "Toglie un debuff a ogni alleato".to_owned(),
        EffectKind::Purge => "Toglie i buff ai nemici".to_owned(),
        EffectKind::Push(tiles) => format!("Spinge indietro di {} caselle", number(tiles)),
        EffectKind::Pull(_) => "Tira il nemico davanti a te".to_owned(),
        EffectKind::PullToPoint(forward) => {
            format!("Raduna a {} caselle davanti a te", number(forward))
        }
        EffectKind::PullToCenter(tiles) => {
            format!(
                "Raduna al centro dell'area, fino a {} caselle",
                number(tiles)
            )
        }
        EffectKind::Repel(_) => "Respinge chi prova a passare".to_owned(),
        EffectKind::DenyPassage => "Impedisce ai nemici di passare".to_owned(),
        EffectKind::Raise(spell) => format!(
            "{times}apre un cerchio sotto i suoi piedi, che resta {} s",
            number(spell.def().area_duration)
        ),
        EffectKind::Apply(dose) => describe_dose(&dose),
    };
    if effect.on_caster && !matches!(effect.kind, EffectKind::HealCaster(_)) {
        format!("Su di te, se colpisci: {text}")
    } else {
        text
    }
}

fn describe_dose(dose: &Dose) -> String {
    format!(
        "{}: {} per {} s",
        dose.def.name,
        dose.def
            .describe_with(dose.damage, dose.healing, dose.shield),
        number(dose.duration)
    )
}

impl StatusDef {
    /// What it does, with its own values.
    pub fn describe(&self) -> String {
        self.describe_with(None, None, self.shield)
    }

    /// What it does, with the values that a spell gave to it. `damage` and
    /// `healing` are those of each tick.
    pub fn describe_with(&self, damage: Option<f32>, healing: Option<f32>, shield: f32) -> String {
        let mut parts = Vec::new();
        for (is_there, text) in [
            (self.stun, "stordisce"),
            (self.root, "blocca sul posto"),
            (self.silence, "impedisce di lanciare spell"),
            (self.taunt, "costringe ad attaccare chi l'ha provocato"),
        ] {
            if is_there {
                parts.push(text.to_owned());
            }
        }
        for effect in self.on_apply {
            if let EffectKind::Damage(amount) = effect.kind {
                parts.push(format!("{} danni subito", number(amount)));
            }
        }
        for effect in self.tick {
            let every = if self.every == 1.0 {
                "al secondo".to_owned()
            } else {
                format!("ogni {} s", number(self.every))
            };
            match effect.kind {
                EffectKind::Damage(amount) => {
                    let school = self.school.map_or("", School::name);
                    let amount = number(damage.unwrap_or(amount));
                    parts.push(format!("{amount} danni {school} {every}"));
                }
                EffectKind::Heal(amount) => {
                    let amount = number(healing.unwrap_or(amount));
                    parts.push(format!("cura {amount} {every}"));
                }
                _ => {}
            }
        }
        if shield > 0.0 {
            parts.push(format!("assorbe {} danni", number(shield)));
        } else if self.health_shield > 0.0 {
            parts.push(format!(
                "assorbe danni pari al {:.0}% della vita massima",
                self.health_shield * 100.0
            ));
        }
        for (label, value) in [
            ("danni dell'attacco", self.attack_dealt),
            ("danni della Q", self.primary_dealt),
            ("cure della Q", self.primary_heal),
            ("danni inflitti", self.dealt),
            ("danni subiti", self.taken),
            ("danni subiti dai giocatori", self.taken_from_players),
            ("cure fatte", self.heal_dealt),
            ("cure ricevute", self.heal_taken),
            ("difesa fisica", self.physical_defence),
            ("difesa magica", self.magic_defence),
            ("movimento", self.speed),
            ("velocità di attacco", self.attack_speed),
            ("Fama guadagnata", self.fame),
            ("vita massima", self.max_health),
            ("rigenerazione del mana", self.mana_regen),
            ("ricariche", self.cooldowns),
            ("danni recuperati come vita", self.lifesteal),
            ("danni restituiti", self.reflect),
        ] {
            if value != 0.0 {
                parts.push(format!("{label} {:+.0}%", value * 100.0));
            }
        }
        if self.untouchable {
            parts.push(
                "immune a tutto, da alleati e nemici, ma non puoi muoverti né agire".to_owned(),
            );
        }
        if self.evasive {
            parts.push("niente di ciò che fanno i nemici ti raggiunge".to_owned());
        }
        if !self.immune_to.is_empty() {
            let names: Vec<_> = self
                .immune_to
                .iter()
                .map(|control| control.name())
                .collect();
            parts.push(format!("immune a {}", names.join(" e ")));
        }
        if self.attack_heal > 0.0 {
            parts.push(format!(
                "ogni attacco ti cura di {}",
                number(self.attack_heal)
            ));
        }
        if let Some(burst) = self.arrow_burst {
            if burst.bonus > 0.0 {
                parts.push(format!("frecce {:+.0}%", burst.bonus * 100.0));
            }
            let mut what = Vec::new();
            if burst.share > 0.0 {
                what.push(format!("{:.0}% dei danni", burst.share * 100.0));
            }
            if burst.damage > 0.0 {
                what.push(format!("{} danni", number(burst.damage)));
            }
            if burst.healing > 0.0 {
                what.push(format!("cura gli alleati di {}", number(burst.healing)));
            }
            if let Some(status) = burst.status {
                what.push(describe_dose(&status));
            }
            parts.push(format!(
                "{} esplodono entro {} caselle: {}",
                match burst.shots {
                    0 => "le frecce".to_owned(),
                    shots => format!("le prossime {shots} frecce che colpiscono"),
                },
                number(burst.radius),
                what.join(", ")
            ));
        }
        if self.stops_projectiles {
            parts.push("ferma i proiettili nemici".to_owned());
        }
        if self.parries > 0.0 {
            parts.push(format!(
                "-{:.0}% ai danni della prima spell nemica che tocca, poi In scia",
                self.parries * 100.0
            ));
        }
        if self.longest > 0.0 {
            parts.push(format!(
                "al massimo {} s di fila, poi non torna per {} s",
                number(self.longest),
                number(self.immunity)
            ));
        }
        if self.stacks_apart {
            parts.push(format!(
                "fino a {} volte, una per chi la lancia",
                self.max_stacks
            ));
        } else if self.max_stacks > 1 {
            parts.push(format!("fino a {} livelli", self.max_stacks));
        }
        if !self.cleansable {
            parts.push("non si può togliere".to_owned());
        }
        parts.join(", ")
    }
}

/// Shows decimals only when there are some.
pub fn number(value: f32) -> String {
    if value.fract().abs() < 0.05 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}").replace('.', ",")
    }
}

#[cfg(test)]
mod tests {
    use crate::{SpellId, StatusId};

    #[test]
    fn descriptions_follow_the_data() {
        for (spell, texts) in [
            (
                SpellId::FireBreath,
                vec![
                    "cono di 60 gradi lungo 8",
                    "4 volte 110 danni magici",
                    "6 danni magici al secondo",
                    "per 4 s",
                ],
            ),
            (
                SpellId::Concentration,
                vec!["Canalizzata per 2 s, resti fermo", "ricariche -80%"],
            ),
            (
                SpellId::VitalShield,
                vec!["assorbe danni pari al 50% della vita massima"],
            ),
            (
                SpellId::RunicDemonArrow,
                vec!["+15% al secondo, +30% al terzo, +100% dal 4° in poi"],
            ),
            (
                SpellId::RunicExplosiveArrows,
                vec!["le prossime 10 frecce che colpiscono esplodono entro 5 caselle"],
            ),
            (
                SpellId::RunicFireArt,
                vec!["3 volte apre un cerchio sotto i suoi piedi, che resta 3 s"],
            ),
            (
                SpellId::FireTongue,
                vec!["Canalizzata per 2,5 s, cammini più piano del 40%"],
            ),
            (
                SpellId::TripleArrow,
                vec!["3 proiettili a ventaglio, fino a 7"],
            ),
            (SpellId::Charge, vec!["Su di te, se colpisci: Pietra"]),
            (SpellId::Light, vec!["alleato ferito più vicino"]),
            (SpellId::HolyShield, vec!["assorbe 130 danni per 6 s"]),
        ] {
            let text = spell.def().describe();
            for part in texts {
                assert!(text.contains(part), "{part:?} is missing in {text:?}");
            }
        }
    }

    #[test]
    fn nothing_is_left_without_a_description() {
        for spell in SpellId::ALL {
            let text = spell.def().describe();
            assert!(text.lines().count() >= 2, "{}: {text}", spell.key());
        }
        for status in StatusId::ALL {
            assert!(!status.def().describe().is_empty(), "{}", status.key());
        }
    }
}
