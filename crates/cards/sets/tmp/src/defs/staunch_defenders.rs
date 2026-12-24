use crate::ids::STAUNCH_DEFENDERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Staunch Defenders: When this creature enters, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STAUNCH_DEFENDERS,
        "Staunch Defenders",
        "{3}{W}{W}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(4))
            .with_text("When this creature enters, you gain 4 life."),
    )
}
