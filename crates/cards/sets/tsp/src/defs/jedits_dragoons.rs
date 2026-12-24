use crate::ids::JEDITS_DRAGOONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Jedit's Dragoons: Vigilance
// When this creature enters, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JEDITS_DRAGOONS,
        "Jedit's Dragoons",
        "{5}{W}",
        &["Cat", "Soldier"],
        2,
        5,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(4))
            .with_text("When this creature enters, you gain 4 life."),
    )
}
