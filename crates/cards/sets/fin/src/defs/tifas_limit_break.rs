use crate::ids::TIFAS_LIMIT_BREAK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Tifa's Limit Break: Tiered (Choose one additional cost.)
// • Somersault — {0} — Target creature gets +2/+2 until end of turn.
// • Meteor Strikes — {2} — Double target creature's power and toughness until end of turn.
// • Final Heaven — {6}{G} — Triple target creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    // Rule 701.10a-c: doubling (tripling) gives +X/+Y, X and Y its power and
    // toughness (twice them) as the effect begins.
    let times = |factor| {
        let of = |what| {
            Amount::Scaled(
                Box::new(Amount::Quantity {
                    // Its own values: doubling may lower it (107.1b).
                    of: Objects::Affected,
                    what,
                }),
                factor,
            )
        };
        Effect::Pump {
            what: Objects::Target(0),
            power: of(Quantity::Power),
            toughness: of(Quantity::Toughness),
        }
    };
    CardDefinition::instant(TIFAS_LIMIT_BREAK, "Tifa's Limit Break", "{G}").tiered(vec![
        ("{0}", vec![TargetSpec::creature()], Effect::pump(0, 2, 2)),
        ("{2}", vec![TargetSpec::creature()], times(1)),
        ("{6}{G}", vec![TargetSpec::creature()], times(2)),
    ])
}
