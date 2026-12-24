use crate::helpers::*;
use crate::ids::EXHUMER_THRULL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Exhumer Thrull: Haunt (When this creature dies, exile it haunting target creature.)
// When this creature enters or the creature it haunts dies, return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXHUMER_THRULL,
        "Exhumer Thrull",
        "{5}{B}",
        &["Thrull"],
        3,
        3,
    )
    .with_ability(Ability::haunt())
    .when_enters_or_haunted_dies(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::ReturnToHand(Objects::Target(0)),
        "When this creature enters or the creature it haunts dies, return target creature card from your graveyard to your hand.",
    )
}
