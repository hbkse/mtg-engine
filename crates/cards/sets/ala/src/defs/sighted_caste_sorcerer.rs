use crate::helpers::*;
use crate::ids::SIGHTED_CASTE_SORCERER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Sighted-Caste Sorcerer: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// {U}: This creature gains shroud until end of turn. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIGHTED_CASTE_SORCERER,
        "Sighted-Caste Sorcerer",
        "{1}{W}",
        &["Human", "Wizard", "Sorcerer"],
        1,
        1,
    )
    .with_ability(Ability::exalted())
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Shroud),
        )
        .with_text("{U}: This creature gains shroud until end of turn."),
    )
}
