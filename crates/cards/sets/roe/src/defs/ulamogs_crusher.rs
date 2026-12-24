use crate::ids::ULAMOGS_CRUSHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Ulamog's Crusher: Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of their choice.)
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULAMOGS_CRUSHER,
        "Ulamog's Crusher",
        "{8}",
        &["Eldrazi"],
        8,
        8,
    )
    .with_ability(Ability::annihilator(2))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
