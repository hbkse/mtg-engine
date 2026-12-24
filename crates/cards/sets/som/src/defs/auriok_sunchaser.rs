use crate::helpers::*;
use crate::ids::AURIOK_SUNCHASER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Auriok Sunchaser: Metalcraft — As long as you control three or more artifacts, this creature gets +2/+2 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURIOK_SUNCHASER,
        "Auriok Sunchaser",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(self_static(
        metalcraft(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(self_static(
        metalcraft(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
