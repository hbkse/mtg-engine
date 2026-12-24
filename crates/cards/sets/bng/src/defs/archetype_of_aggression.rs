use crate::ids::ARCHETYPE_OF_AGGRESSION;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Archetype of Aggression: Creatures you control have trample.
// Creatures your opponents control lose trample and can't have or gain trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHETYPE_OF_AGGRESSION,
        "Archetype of Aggression",
        "{1}{R}{R}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::grant(
        ObjectFilter::creature().you_control(),
        Keyword::Trample,
    ))
    .with_ability(Ability::Static(StaticAbility::CantHaveKeyword {
        filter: ObjectFilter::creature().opponent_controls(),
        keyword: Keyword::Trample,
    }))
}
