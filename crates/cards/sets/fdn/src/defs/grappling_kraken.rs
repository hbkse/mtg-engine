use crate::helpers::*;
use crate::ids::GRAPPLING_KRAKEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Grappling Kraken: Landfall — Whenever a land you control enters, tap target creature an opponent controls and put a stun counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAPPLING_KRAKEN,
        "Grappling Kraken",
        "{4}{U}{U}",
        &["Kraken"],
        5,
        6,
    )
    .with_ability(Ability::triggered(
        landfall(),
        vec![TargetSpec::creature().opponent_controls()],
        Effect::seq(vec![
            Effect::Tap(Objects::Target(0)),
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: named("stun"),
                count: Amount::Fixed(1),
            },
        ]),
    ).with_text("Landfall — Whenever a land you control enters, tap target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)"))
}
