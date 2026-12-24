use crate::ids::AEGIS_OF_THE_GODS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};

// Aegis of the Gods: You have hexproof. (You can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AEGIS_OF_THE_GODS,
        "Aegis of the Gods",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::Static(StaticAbility::you_have(Ability::Keyword(
        Keyword::Hexproof,
    ))))
}
