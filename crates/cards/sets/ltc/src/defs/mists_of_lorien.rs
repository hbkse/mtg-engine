use crate::helpers::*;
use crate::ids::MISTS_OF_LORIEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Mists of Lórien: Replicate {U} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
// Return target nonland permanent and each other nonland permanent with the same mana value as that permanent to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MISTS_OF_LORIEN, "Mists of Lórien", "{2}{U}")
        .with_ability(Ability::replicate("{U}"))
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            // The target is among them: a nonland permanent with its own mana
            // value.
            Effect::ReturnToHand(Objects::Matching(nonland_permanent().mana_value_amount(
                Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            ))),
        )
}
