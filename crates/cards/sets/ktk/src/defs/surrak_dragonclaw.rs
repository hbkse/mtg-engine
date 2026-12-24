use crate::helpers::*;
use crate::ids::SURRAK_DRAGONCLAW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Surrak Dragonclaw: Flash
// This spell can't be countered.
// Creature spells you control can't be countered.
// Other creatures you control have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURRAK_DRAGONCLAW,
        "Surrak Dragonclaw",
        "{2}{G}{U}{R}",
        &["Human", "Warrior"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell()
            .with_type(CardType::Creature)
            .you_control(),
    )))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().other(),
        ability: Box::new(Ability::Keyword(Keyword::Trample)),
    }))
}
