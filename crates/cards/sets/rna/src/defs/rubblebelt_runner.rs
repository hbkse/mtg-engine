use crate::ids::RUBBLEBELT_RUNNER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;
// Rubblebelt Runner: This creature can't be blocked by creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUBBLEBELT_RUNNER,
        "Rubblebelt Runner",
        "{1}{R}{G}",
        &["Lizard", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().token(true)),
    }))
}
