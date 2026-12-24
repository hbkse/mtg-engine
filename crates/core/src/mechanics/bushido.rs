//! Bushido (rule 702.45): a triggered ability built from `Trigger::Blocks`
//! and `Trigger::BecomesBlocked` and a pump of the creature itself.
//!
//! - 702.45a: "Whenever this creature blocks or becomes blocked, it gets
//!   +N/+N until end of turn." 509.3a / 509.3c: once, however many
//!   creatures it blocks or block it.
//! - 702.45b: each instance is its own triggered ability.
//! - "Bushido X, where X is [amount]": X is computed as the ability
//!   resolves (702.1b, 608.2h).
//! - "Each point of bushido it has" is `Quantity::TotalBushido`: the N of
//!   each of its bushido abilities, an X computed as it is asked.

use crate::ability::{Ability, Trigger};
use crate::effect::{Amount, Effect, Objects};
use crate::target::ObjectFilter;

impl Ability {
    /// Bushido N (rule 702.45a).
    pub fn bushido(n: u32) -> Ability {
        Self::bushido_ability(
            Amount::Fixed(n as i32),
            &format!(
                "Bushido {n} (Whenever this creature blocks or becomes blocked, it gets +{n}/+{n} until end of turn.)"
            ),
        )
    }

    /// "Bushido X, where X is [amount]" (rule 702.45a, X computed as it
    /// resolves).
    pub fn bushido_x(x: Amount) -> Ability {
        Self::bushido_ability(
            x,
            "Bushido X (Whenever this creature blocks or becomes blocked, it gets +X/+X until end of turn.)",
        )
    }

    fn bushido_ability(n: Amount, text: &str) -> Ability {
        let this = ObjectFilter::attached_self;
        let ability = Self::triggered(
            Trigger::AnyOf(vec![
                Trigger::Blocks {
                    what: this(),
                    each_creature: false,
                    blocked: None,
                },
                Trigger::BecomesBlocked {
                    what: this(),
                    each_creature: false,
                    by: None,
                },
            ]),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: n.clone(),
                toughness: n,
            },
        )
        .with_text(text);
        match ability {
            Ability::Triggered(mut t) => {
                t.bushido = true;
                Ability::Triggered(t)
            }
            other => other,
        }
    }
}

/// The N of a bushido ability (rule 702.45a); `None` for any other.
pub(crate) fn points(ability: &Ability) -> Option<&Amount> {
    match ability {
        Ability::Triggered(t) if t.bushido => match &t.effect {
            Effect::Pump { power, .. } => Some(power),
            _ => None,
        },
        _ => None,
    }
}
