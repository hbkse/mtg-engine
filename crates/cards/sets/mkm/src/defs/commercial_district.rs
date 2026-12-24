use crate::ids::COMMERCIAL_DISTRICT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::*;

// Commercial District: ({T}: Add {R} or {G}.)
// This land enters tapped.
// When this land enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::land(COMMERCIAL_DISTRICT, "Commercial District")
        .with_subtypes(&["Mountain", "Forest"])
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::when_enters(Effect::surveil(1))
                .with_text("When this land enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)"),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, Green]))
}
