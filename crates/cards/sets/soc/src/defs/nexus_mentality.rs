use crate::helpers::*;
use crate::ids::NEXUS_MENTALITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nexus Mentality: Choose one. If you control a commander as you cast this spell, you may choose both instead.
// • Move all counters from target nonland permanent you control onto another target nonland permanent you control.
// • Remove all counters from target nonland permanent you control. Draw a card for each counter removed this way.
pub fn card() -> CardDefinition {
    let yours = || nonland_permanent().you_control();
    CardDefinition::instant(NEXUS_MENTALITY, "Nexus Mentality", "{3}{U}")
        .modal(vec![
            (
                vec![
                    TargetSpec::object(yours()),
                    TargetSpec::object(yours().other_than_target(0)),
                ],
                // Rule 122.5: if either target is illegal, nothing moves.
                Effect::MoveAllCounters {
                    from: Objects::Target(0),
                    to: Objects::Target(1),
                },
            ),
            (
                vec![TargetSpec::object(yours())],
                Effect::seq(vec![
                    Effect::RemoveAllCounters(Objects::Target(0)).named("removed"),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::named("removed"),
                    },
                ]),
            ),
        ])
        // Rules 700.2d / 601.2b: "you may choose both instead", judged as the
        // modes are chosen; 903.3: any commander, not only yours.
        .choosing_more_if(
            control_at_least(ObjectFilter::permanent().commander(), 1),
            1,
            2,
        )
}
