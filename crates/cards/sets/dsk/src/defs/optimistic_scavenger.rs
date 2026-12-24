use crate::helpers::*;
use crate::ids::OPTIMISTIC_SCAVENGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Optimistic Scavenger: Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OPTIMISTIC_SCAVENGER,
        "Optimistic Scavenger",
        "{W}",
        &["Human", "Scout"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            eerie(),
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, put a +1/+1 counter on target creature."),
    )
}
