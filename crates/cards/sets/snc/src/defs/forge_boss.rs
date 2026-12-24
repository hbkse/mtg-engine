use crate::helpers::*;
use crate::ids::FORGE_BOSS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Forge Boss: Whenever you sacrifice one or more other creatures, this creature deals 2 damage to each opponent. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORGE_BOSS,
        "Forge Boss",
        "{2}{B}{R}",
        &["Human", "Warrior"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Sacrificed)
                    .object(ObjectFilter::creature().other())
                    .by(Who::You),
            ),
            vec![],
            damage_each_opponent(2),
        )
        .with_text("Whenever you sacrifice one or more other creatures, this creature deals 2 damage to each opponent. This ability triggers only once each turn."),
    )
}
