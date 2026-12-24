use crate::helpers::*;
use crate::ids::PYRRHIC_BLAST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Pyrrhic Blast: As an additional cost to cast this spell, sacrifice a creature.
// Pyrrhic Blast deals damage equal to the sacrificed creature's power to any target. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PYRRHIC_BLAST, "Pyrrhic Blast", "{3}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                // Rule 608.2h: the sacrificed creature's power as it last
                // existed on the battlefield.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::Power,
                    },
                },
                Effect::draw(1),
            ]),
        )
}
