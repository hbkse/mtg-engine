use crate::ids::STOIC_CHAMPION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;

// Stoic Champion: Whenever a player cycles a card, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STOIC_CHAMPION,
        "Stoic Champion",
        "{W}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Cycled)),
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Whenever a player cycles a card, this creature gets +2/+2 until end of turn."),
    )
}
