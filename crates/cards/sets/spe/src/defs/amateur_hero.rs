use crate::helpers::*;
use crate::ids::AMATEUR_HERO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Amateur Hero: When this creature enters, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMATEUR_HERO,
        "Amateur Hero",
        "{2}{W}",
        &["Human", "Hero"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    )
}
