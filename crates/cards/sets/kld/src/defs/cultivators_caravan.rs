use crate::ids::CULTIVATORS_CARAVAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Cultivator's Caravan: {T}: Add one mana of any color. Crew 3
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CULTIVATORS_CARAVAN, "Cultivator's Caravan", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_ability(Ability::tap_for_mana_of_choice(&[
            White, Blue, Black, Red, Green,
        ]))
        .with_ability(Ability::crew(3))
}
