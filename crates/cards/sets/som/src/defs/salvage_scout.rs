use crate::helpers::*;
use crate::ids::SALVAGE_SCOUT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Salvage Scout: {W}, Sacrifice this creature: Return target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SALVAGE_SCOUT,
        "Salvage Scout",
        "{W}",
        &["Human", "Scout"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Artifact),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{W}, Sacrifice this creature: Return target artifact card from your graveyard to your hand."),
    )
}
