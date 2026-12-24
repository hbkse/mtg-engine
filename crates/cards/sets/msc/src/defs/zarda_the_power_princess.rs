use crate::ids::ZARDA_THE_POWER_PRINCESS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Zarda, the Power Princess: Flying
// Other Heroes you control have exalted. (Whenever a creature you control attacks alone, it gets +1/+1 until end of turn for each instance of exalted among permanents you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZARDA_THE_POWER_PRINCESS,
        "Zarda, the Power Princess",
        "{3}{W}",
        &["Human", "Warrior", "Hero"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent()
            .you_control()
            .other()
            .subtype("Hero"),
        ability: Box::new(Ability::exalted()),
    }))
}
