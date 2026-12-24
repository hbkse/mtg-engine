use crate::ids::SPIRIT_OF_THE_HEARTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Spirit of the Hearth: Flying
// You have hexproof. (You can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIRIT_OF_THE_HEARTH,
        "Spirit of the Hearth",
        "{4}{W}{W}",
        &["Cat", "Spirit"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::you_have(Ability::Keyword(
        Keyword::Hexproof,
    ))))
}
