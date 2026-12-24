use crate::ids::BATTLE_MAD_RONIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Battle-Mad Ronin: Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLE_MAD_RONIN,
        "Battle-Mad Ronin",
        "{1}{R}",
        &["Human", "Samurai"],
        1,
        1,
    )
    .with_ability(Ability::bushido(2))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
