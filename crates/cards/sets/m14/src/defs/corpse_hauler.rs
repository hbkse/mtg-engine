use crate::helpers::*;
use crate::ids::CORPSE_HAULER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Corpse Hauler: {2}{B}, Sacrifice this creature: Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORPSE_HAULER,
        "Corpse Hauler",
        "{1}{B}",
        &["Human", "Rogue"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::SacrificeThis],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{2}{B}, Sacrifice this creature: Return target creature card from your graveyard to your hand."),
    )
}
