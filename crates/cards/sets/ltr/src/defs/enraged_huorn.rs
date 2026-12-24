use crate::ids::ENRAGED_HUORN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Enraged Huorn: Trample
// When this creature enters, the Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENRAGED_HUORN,
        "Enraged Huorn",
        "{4}{G}",
        &["Treefolk"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::ring_tempts_you())
            .with_text("When this creature enters, the Ring tempts you."),
    )
}
