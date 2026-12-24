use crate::ids::CHEMISTERS_TRICK;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chemister's Trick: Target creature you don't control gets -2/-0 until end of turn and attacks this turn if able.
// Overload {3}{U}{R} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHEMISTERS_TRICK, "Chemister's Trick", "{U}{R}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Fixed(-2),
                    toughness: Amount::Fixed(0),
                },
                // Rule 508.1d: a requirement for this turn.
                Effect::restrict(Objects::Target(0), Restriction::attacks_this_turn_if_able()),
            ]),
        )
        .with_overload(
            "{3}{U}{R}",
            Effect::seq(vec![
                // Only the creatures there as it resolves are affected, by
                // both parts (ruling).
                Effect::Call {
                    name: "each".into(),
                    what: Objects::Matching(ObjectFilter::creature().opponent_controls()),
                },
                Effect::Pump {
                    what: Objects::named("each"),
                    power: Amount::Fixed(-2),
                    toughness: Amount::Fixed(0),
                },
                // Rule 508.1d: a requirement for this turn.
                Effect::restrict(
                    Objects::named("each"),
                    Restriction::attacks_this_turn_if_able(),
                ),
            ]),
        )
}
