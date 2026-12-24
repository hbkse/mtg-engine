//! Rampage (rule 702.23): a triggered ability, built from
//! `Trigger::BecomesBlocked` and a pump of the creature itself by an amount
//! counted as the ability resolves (702.23b: once, so blockers added or
//! removed later don't change it); nothing in the engine knows about it.
//! Each instance is its own triggered ability, so several trigger
//! separately (702.23c).

use crate::ability::{Ability, Trigger};
use crate::effect::{Aggregate, Amount, Condition, Effect, Objects};
use crate::target::ObjectFilter;

impl Ability {
    /// Rampage N (rule 702.23a): "Whenever this creature becomes blocked,
    /// it gets +N/+N until end of turn for each creature blocking it beyond
    /// the first."
    pub fn rampage(n: i32) -> Ability {
        let blockers = Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::creature().in_combat_with_source()),
            what: Aggregate::Count,
        };
        // "Beyond the first": none with fewer than two blockers left.
        let bonus = Amount::IfElse {
            condition: Box::new(Condition::AmountAtLeast {
                amount: blockers.clone(),
                n: 2,
            }),
            then: Box::new(Amount::Scaled(
                Box::new(Amount::Plus(Box::new(blockers), -1)),
                n,
            )),
            otherwise: Box::new(Amount::Fixed(0)),
        };
        Self::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: bonus.clone(),
                toughness: bonus,
            },
        )
        .with_text(&format!(
            "Rampage {n} (Whenever this creature becomes blocked, it gets +{n}/+{n} until end of turn for each creature blocking it beyond the first.)"
        ))
    }
}

/// `KeywordAbility::Rampage`: whether the ability is a rampage ability,
/// whatever its number.
pub(crate) fn is_rampage(ability: &Ability) -> bool {
    match ability {
        Ability::Triggered(t) => {
            let Effect::Pump {
                power: Amount::IfElse { then, .. },
                ..
            } = &t.effect
            else {
                return false;
            };
            matches!(&**then, Amount::Scaled(_, n) if *ability == Ability::rampage(*n))
        }
        _ => false,
    }
}
