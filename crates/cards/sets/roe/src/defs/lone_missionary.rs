use crate::ids::LONE_MISSIONARY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Lone Missionary: When this creature enters, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LONE_MISSIONARY,
        "Lone Missionary",
        "{1}{W}",
        &["Kor", "Monk"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(4))
            .with_text("When this creature enters, you gain 4 life."),
    )
}
