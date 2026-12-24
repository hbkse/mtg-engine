use crate::helpers::*;
use crate::ids::SAVIOR_OF_THE_SMALL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Savior of the Small: Survival — At the beginning of your second main phase, if this creature is tapped, return target creature card with mana value 3 or less from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAVIOR_OF_THE_SMALL,
        "Savior of the Small",
        "{3}{W}",
        &["Kor", "Survivor"],
        3,
        4,
    )
    .with_ability(survival(
        vec![TargetSpec::object(
            creature_card_in_your_graveyard().max_mana_value(3),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
        "Survival — At the beginning of your second main phase, if this creature is tapped, return target creature card with mana value 3 or less from your graveyard to your hand.",
    ))
}
