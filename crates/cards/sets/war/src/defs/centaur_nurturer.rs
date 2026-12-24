use crate::helpers::*;
use crate::ids::CENTAUR_NURTURER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Centaur Nurturer: When this creature enters, you gain 3 life.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CENTAUR_NURTURER,
        "Centaur Nurturer",
        "{3}{G}",
        &["Centaur", "Druid"],
        2,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
