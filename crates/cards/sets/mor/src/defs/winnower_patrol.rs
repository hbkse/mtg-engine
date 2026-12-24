use crate::helpers::*;
use crate::ids::WINNOWER_PATROL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Winnower Patrol: Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINNOWER_PATROL,
        "Winnower Patrol",
        "{2}{G}",
        &["Elf", "Warrior"],
        3,
        2,
    )
    .with_ability(kinship(
        plus_one_counter(Objects::This),
        "Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, put a +1/+1 counter on this creature.",
    ))
}
