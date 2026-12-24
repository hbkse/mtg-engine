use crate::ids::MESA_CAVALIER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mesa Cavalier: Flying
// When this creature enters, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MESA_CAVALIER,
        "Mesa Cavalier",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    )
}
