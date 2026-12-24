use crate::helpers::*;
use crate::ids::LAVACORE_ELEMENTAL;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;

// Lavacore Elemental: Vanishing 1 (This creature enters with a time counter on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
// Whenever a creature you control deals combat damage to a player, put a time counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAVACORE_ELEMENTAL,
        "Lavacore Elemental",
        "{2}{R}",
        &["Elemental"],
        5,
        3,
    )
    .vanishing(Some(1))
    .with_ability(
        // Once for each creature that deals the damage.
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            put_counters(Objects::This, CounterKind::time(), 1),
        )
        .with_text("Whenever a creature you control deals combat damage to a player, put a time counter on this creature."),
    )
}
