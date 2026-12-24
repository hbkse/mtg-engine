use crate::ids::GUARDIAN_AUGMENTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;
// Guardian Augmenter: Flash
// Commander creatures you control get +2/+2.
// Commanders you control have hexproof.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_AUGMENTER,
        "Guardian Augmenter",
        "{2}{G}",
        &["Troll", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(
        ObjectFilter::creature().commander().you_control(),
        2,
        2,
    ))
    .with_ability(Ability::grant(
        ObjectFilter::permanent().commander().you_control(),
        Keyword::Hexproof,
    ))
}
