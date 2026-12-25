//! Text for the player, built from the same data that runs the spells.

use super::{Effect, EffectKind, Shape, Side, SpellDef, StatusDef, Targeting};

impl SpellDef {
    pub fn describe(&self) -> String {
        let mut lines = vec![self.describe_aim()];
        // Identical steps are told once, with their count.
        let mut index = 0;
        while index < self.steps.len() {
            let step = &self.steps[index];
            let count = self.steps[index..]
                .iter()
                .take_while(|other| other.effects == step.effects)
                .count();
            for effect in step.effects {
                lines.push(describe_effect(effect, count));
            }
            index += count;
        }
        let cast = if self.is_instant() {
            "istantanea".to_owned()
        } else {
            format!("lancio {} s", number(self.cast_time))
        };
        if self.mana > 0.0 {
            lines.push(format!("Costa {} mana", number(self.mana)));
        }
        lines.push(format!("Ricarica {} s, {cast}", number(self.cooldown)));
        lines.join("\n")
    }

    fn describe_aim(&self) -> String {
        let shape = self.steps.first().map_or(Shape::Unit, |step| step.shape);
        let area = match shape {
            Shape::Unit => String::new(),
            Shape::Circle { radius } => format!(", cerchio di raggio {}", number(radius)),
            Shape::Cone { length, angle } => {
                format!(", cono di {} gradi lungo {}", number(angle), number(length))
            }
            Shape::Line { length, width } => {
                format!(", linea lunga {} e larga {}", number(length), number(width))
            }
        };
        let aim = match self.targeting {
            // Players have no allies but themselves.
            Targeting::Caster | Targeting::Unit(Side::Allied) => "Su di te".to_owned(),
            Targeting::Unit(Side::Hostile) => format!("Un nemico entro {}", number(self.range)),
            Targeting::Ground => format!("Un punto entro {}", number(self.range)),
            Targeting::Direction => "In una direzione".to_owned(),
        };
        aim + &area
    }
}

fn describe_effect(effect: &Effect, count: usize) -> String {
    let times = if count > 1 {
        format!("{count} volte ")
    } else {
        String::new()
    };
    match effect.kind {
        EffectKind::Damage(amount) => format!("{times}{} danni", number(amount)),
        EffectKind::Heal(amount) => format!("{times}cura {}", number(amount)),
        EffectKind::Cleanse => "Rimuove tutti i debuff".to_owned(),
        EffectKind::Apply(status) => describe_status(status),
    }
}

fn describe_status(status: &StatusDef) -> String {
    let mut parts = Vec::new();
    if status.stun {
        parts.push("stordisce".to_owned());
    }
    for (label, value) in [
        ("danni inflitti", status.dealt),
        ("danni subiti", status.taken),
        ("movimento", status.speed),
    ] {
        if value != 0.0 {
            parts.push(format!("{label} {:+.0}%", value * 100.0));
        }
    }
    format!(
        "{}: {} per {} s",
        status.name,
        parts.join(", "),
        number(status.duration)
    )
}

/// Shows decimals only when there are some.
fn number(value: f32) -> String {
    if value.fract().abs() < 0.05 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}").replace('.', ",")
    }
}

#[cfg(test)]
mod tests {
    use crate::SpellId;

    #[test]
    fn descriptions_follow_the_data() {
        let text = SpellId::FireBreath.def().describe();
        assert!(text.contains("cono di 60 gradi lungo 8"), "{text}");
        assert!(text.contains("4 volte 90 danni"), "{text}");
        assert!(text.contains("danni subiti +10% per 6 s"), "{text}");
    }
}
