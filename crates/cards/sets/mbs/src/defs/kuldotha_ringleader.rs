use crate::ids::KULDOTHA_RINGLEADER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Kuldotha Ringleader: Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KULDOTHA_RINGLEADER,
        "Kuldotha Ringleader",
        "{4}{R}",
        &["Giant", "Berserker"],
        4,
        4,
    )
    .with_ability(Ability::battle_cry())
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
