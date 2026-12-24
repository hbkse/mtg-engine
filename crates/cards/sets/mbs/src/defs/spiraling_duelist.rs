use crate::helpers::*;
use crate::ids::SPIRALING_DUELIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Spiraling Duelist: Metalcraft — This creature has double strike as long as you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIRALING_DUELIST,
        "Spiraling Duelist",
        "{2}{R}{R}",
        &["Human", "Berserker"],
        3,
        1,
    )
    .with_ability(self_static(
        metalcraft(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
        },
    ))
}
