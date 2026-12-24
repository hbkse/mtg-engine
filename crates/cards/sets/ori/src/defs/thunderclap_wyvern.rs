use crate::ids::THUNDERCLAP_WYVERN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Thunderclap Wyvern: Flash (You may cast this spell any time you could cast an instant.)
// Flying
// Other creatures you control with flying get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERCLAP_WYVERN,
        "Thunderclap Wyvern",
        "{2}{W}{U}",
        &["Drake"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(Ability::anthem(
        ObjectFilter::creature()
            .you_control()
            .with_keyword(Keyword::Flying)
            .other(),
        1,
        1,
    ))
}
