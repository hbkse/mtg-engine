use crate::helpers::*;
use crate::ids::RETREAT_TO_VALAKUT;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Retreat to Valakut: Landfall — Whenever a land you control enters, choose one —
// • Target creature gets +2/+0 until end of turn.
// • Target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RETREAT_TO_VALAKUT, "Retreat to Valakut", "{2}{R}").with_ability(
        Ability::triggered_modal(
            landfall(),
            None,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: Amount::Fixed(2),
                        toughness: Amount::Fixed(0),
                    },
                ),
                (
                    vec![TargetSpec::creature()],
                    Effect::restrict(Objects::Target(0), Restriction::CantBlock),
                ),
            ],
            false,
        )
        .with_text("Landfall — Whenever a land you control enters, choose one —\n• Target creature gets +2/+0 until end of turn.\n• Target creature can't block this turn."),
    )
}
