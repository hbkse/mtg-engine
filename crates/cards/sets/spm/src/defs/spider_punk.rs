use crate::ids::SPIDER_PUNK;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Spider-Punk: Riot (This creature enters with your choice of a +1/+1 counter or haste.)
// Other Spiders you control have riot.
// Spells and abilities can't be countered.
// Damage can't be prevented.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_PUNK,
        "Spider-Punk",
        "{1}{R}",
        &["Spider", "Human", "Hero"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::riot())
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent()
            .subtype("Spider")
            .you_control()
            .other(),
        ability: Box::new(Ability::riot()),
    }))
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell(),
    )))
    .with_ability(Ability::Static(StaticAbility::abilities_cant_be_countered()))
    .with_ability(Ability::Static(StaticAbility::damage_cant_be_prevented()))
}
