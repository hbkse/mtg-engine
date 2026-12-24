use crate::ids::WILDWOOD_GEIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wildwood Geist: During your turn, this creature gets +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDWOOD_GEIST,
        "Wildwood Geist",
        "{4}{G}",
        &["Spirit"],
        3,
        3,
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}
