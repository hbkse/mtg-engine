use crate::helpers::*;
use crate::ids::VIGILANT_SENTRY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vigilant Sentry: Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1 and has "{T}: Target attacking or blocking creature gets +3/+3 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIGILANT_SENTRY,
        "Vigilant Sentry",
        "{1}{W}{W}",
        &["Human", "Nomad"],
        2,
        2,
    )
    .with_ability(threshold_pump(1, 1))
    .with_ability(threshold_has(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::pump(0, 3, 3),
        )
        .with_text("{T}: Target attacking or blocking creature gets +3/+3 until end of turn."),
    ))
}
