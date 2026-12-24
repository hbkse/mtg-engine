use crate::helpers::*;
use crate::ids::BRAWL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brawl: Until end of turn, all creatures gain "{T}: This creature deals damage equal to its power to target creature."
pub fn card() -> CardDefinition {
    // Rule 611.2c: the creatures on the battlefield as it resolves.
    CardDefinition::instant(BRAWL, "Brawl", "{3}{R}{R}").spell(
        vec![],
        Effect::gain_ability(
            Objects::Matching(ObjectFilter::creature()),
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("{T}: This creature deals damage equal to its power to target creature."),
        ),
    )
}
