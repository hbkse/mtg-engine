use crate::helpers::*;
use crate::ids::LORD_XANDER_THE_COLLECTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Lord Xander, the Collector: When Lord Xander enters, target opponent discards half the cards in their hand, rounded down.
// Whenever Lord Xander attacks, defending player mills half their library, rounded down.
// When Lord Xander dies, target opponent sacrifices half the nonland permanents they control of their choice, rounded down.
pub fn card() -> CardDefinition {
    // Rule 107.1a: rounded down.
    let half = |of: Amount| Amount::Half {
        of: Box::new(of),
        round_up: false,
    };
    CardDefinition::creature(
        LORD_XANDER_THE_COLLECTOR,
        "Lord Xander, the Collector",
        "{4}{U}{B}{R}",
        &["Vampire", "Demon", "Noble"],
        6,
        6,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(half(count(
                    ObjectFilter::card_in_hand().controlled_by_target(0),
                ))),
            },
        )
        .with_text("When Lord Xander enters, target opponent discards half the cards in their hand, rounded down."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Mill {
                player: PlayerRef::DefendingPlayer,
                count: half(count(
                    ObjectFilter::card_in_library().controlled_by(ControllerFilter::DefendingPlayer),
                )),
            },
        )
        .with_text("Whenever Lord Xander attacks, defending player mills half their library, rounded down."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::opponent()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: nonland_permanent(),
                count: half(count(nonland_permanent().controlled_by_target(0))),
            },
        )
        .with_text("When Lord Xander dies, target opponent sacrifices half the nonland permanents they control of their choice, rounded down."),
    )
}
