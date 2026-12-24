use crate::helpers::*;
use crate::ids::FELHIDE_BRAWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Felhide Brawler: This creature can't block unless you control another Minotaur.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FELHIDE_BRAWLER,
        "Felhide Brawler",
        "{1}{B}",
        &["Minotaur"],
        2,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(control_at_least(
            ObjectFilter::permanent().subtype("Minotaur").other(),
            1,
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        },
    ))
}
