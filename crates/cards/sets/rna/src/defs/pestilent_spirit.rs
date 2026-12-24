use crate::helpers::*;
use crate::ids::PESTILENT_SPIRIT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Pestilent Spirit: Menace, deathtouch
// Instant and sorcery spells you control have deathtouch. (Any amount of damage they deal to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PESTILENT_SPIRIT,
        "Pestilent Spirit",
        "{2}{B}",
        &["Spirit"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Menace, Keyword::Deathtouch])
    .with_ability(Ability::grant(
        instant_or_sorcery_spell().you_control(),
        Keyword::Deathtouch,
    ))
}
