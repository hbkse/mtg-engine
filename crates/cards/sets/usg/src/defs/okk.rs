use crate::ids::OKK;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Okk: This creature can't attack unless a creature with greater power also attacks.
// This creature can't block unless a creature with greater power also blocks.
// Rule 608.2h: "greater power" than this creature's as the declaration is
// checked.
pub fn card() -> CardDefinition {
    let greater = || {
        ObjectFilter::creature().min_power_amount(Amount::Plus(
            Box::new(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            }),
            1,
        ))
    };
    CardDefinition::creature(OKK, "Okk", "{1}{R}", &["Goblin"], 4, 4)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackUnlessOthersAttack {
                at_least: 1,
                others: greater(),
            },
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlockUnlessOthersBlock {
                at_least: 1,
                others: greater(),
            },
        }))
}
