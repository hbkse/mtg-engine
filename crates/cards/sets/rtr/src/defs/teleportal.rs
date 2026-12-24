use crate::ids::TELEPORTAL;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Teleportal: Target creature you control gets +1/+0 until end of turn and can't be blocked this turn.
// Overload {3}{U}{R} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TELEPORTAL, "Teleportal", "{U}{R}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            ]),
        )
        .with_overload(
            "{3}{U}{R}",
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().you_control()),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                Effect::restrict(
                    Objects::Matching(ObjectFilter::creature().you_control()),
                    Restriction::CantBeBlocked,
                ),
            ]),
        )
}
