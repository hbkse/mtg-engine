use crate::ids::ARCHETYPE_OF_COURAGE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Archetype of Courage: Creatures you control have first strike.
// Creatures your opponents control lose first strike and can't have or gain first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHETYPE_OF_COURAGE,
        "Archetype of Courage",
        "{1}{W}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::grant(
        ObjectFilter::creature().you_control(),
        Keyword::FirstStrike,
    ))
    .with_ability(Ability::Static(StaticAbility::CantHaveKeyword {
        filter: ObjectFilter::creature().opponent_controls(),
        keyword: Keyword::FirstStrike,
    }))
}
