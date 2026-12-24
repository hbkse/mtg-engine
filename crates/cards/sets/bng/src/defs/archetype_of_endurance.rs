use crate::ids::ARCHETYPE_OF_ENDURANCE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Archetype of Endurance: Creatures you control have hexproof.
// Creatures your opponents control lose hexproof and can't have or gain hexproof.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHETYPE_OF_ENDURANCE,
        "Archetype of Endurance",
        "{6}{G}{G}",
        &["Boar"],
        6,
        5,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::grant(
        ObjectFilter::creature().you_control(),
        Keyword::Hexproof,
    ))
    .with_ability(Ability::Static(StaticAbility::CantHaveKeyword {
        filter: ObjectFilter::creature().opponent_controls(),
        keyword: Keyword::Hexproof,
    }))
}
