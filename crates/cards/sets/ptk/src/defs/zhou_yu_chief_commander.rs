use crate::ids::ZHOU_YU_CHIEF_COMMANDER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Zhou Yu, Chief Commander: Zhou Yu can't attack unless defending player controls an Island.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZHOU_YU_CHIEF_COMMANDER,
        "Zhou Yu, Chief Commander",
        "{5}{U}{U}",
        &["Human", "Soldier"],
        8,
        8,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_unless_defending_player_controls(
            ObjectFilter::permanent().subtype("Island"),
        ),
    }))
}
