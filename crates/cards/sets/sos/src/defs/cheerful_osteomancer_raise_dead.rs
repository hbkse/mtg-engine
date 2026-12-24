use crate::helpers::*;
use crate::ids::CHEERFUL_OSTEOMANCER_RAISE_DEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Cheerful Osteomancer: This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Raise Dead: Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHEERFUL_OSTEOMANCER_RAISE_DEAD,
        "Cheerful Osteomancer",
        "{3}{B}",
        &["Orc", "Warlock"],
        4,
        2,
    )
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::sorcery(CHEERFUL_OSTEOMANCER_RAISE_DEAD, "Raise Dead", "{B}").spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    )
}
