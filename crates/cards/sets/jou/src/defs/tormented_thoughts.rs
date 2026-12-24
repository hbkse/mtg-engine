use crate::helpers::*;
use crate::ids::TORMENTED_THOUGHTS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Tormented Thoughts: As an additional cost to cast this spell, sacrifice a creature.
// Target player discards a number of cards equal to the sacrificed creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TORMENTED_THOUGHTS, "Tormented Thoughts", "{2}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![TargetSpec::player()],
            // Rule 608.2h: the sacrificed creature's power as it last
            // existed on the battlefield.
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::Power,
                }),
            },
        )
}
