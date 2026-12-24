use crate::helpers::*;
use crate::ids::AURIOK_EDGEWRIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Auriok Edgewright: Metalcraft — This creature has double strike as long as you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURIOK_EDGEWRIGHT,
        "Auriok Edgewright",
        "{W}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(self_static(
        metalcraft(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
        },
    ))
}
