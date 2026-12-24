use crate::ids::WARY_THESPIAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wary Thespian: When this creature enters or dies, surveil 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARY_THESPIAN,
        "Wary Thespian",
        "{1}{G}",
        &["Cat", "Druid"],
        3,
        1,
    )
    .with_ability(Ability::when_enters(Effect::surveil(1)).with_text("When this creature enters or dies, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)"))
    .with_ability(Ability::when_dies(Effect::surveil(1)).with_text("When this creature enters or dies, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)"))
}
