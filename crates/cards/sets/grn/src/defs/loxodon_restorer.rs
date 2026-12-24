use crate::ids::LOXODON_RESTORER;
use mtg_engine_core::ability::{Ability, Keyword::Convoke};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Loxodon Restorer: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// When this creature enters, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOXODON_RESTORER,
        "Loxodon Restorer",
        "{4}{W}{W}",
        &["Elephant", "Cleric"],
        3,
        4,
    )
    .with_keywords(&[Convoke])
    .with_ability(
        Ability::when_enters(Effect::gain_life(4))
            .with_text("When this creature enters, you gain 4 life."),
    )
}
