use crate::ids::SOLARIUM_SENTRY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Solarium Sentry: Whenever an opponent casts a spell with mana value 2 or less, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLARIUM_SENTRY,
        "Solarium Sentry",
        "{G}{W}",
        &["Cat", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell().max_mana_value(2)),
            vec![],
            Effect::gain_life(2),
        )
        .with_text(
            "Whenever an opponent casts a spell with mana value 2 or less, you gain 2 life.",
        ),
    )
}
