use crate::ids::MOGG_SENTRY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Mogg Sentry: Whenever an opponent casts a spell, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOGG_SENTRY,
        "Mogg Sentry",
        "{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text(
            "Whenever an opponent casts a spell, this creature gets +2/+2 until end of turn.",
        ),
    )
}
