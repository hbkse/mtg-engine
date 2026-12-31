use crate::helpers::*;
use crate::ids::THE_GREAT_GOBLIN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Great Goblin: Whenever you put one or more counters on a Goblin, Orc, or Army you control, The Great Goblin deals 2 damage to target opponent.
// Whenever another Goblin, Orc, or Army you control dies, exile the top card of your library. You may play it until the end of your next turn.
pub fn card() -> CardDefinition {
    let goblin_orc_or_army = |f: ObjectFilter| {
        f.subtype("Goblin")
            .subtype("Orc")
            .subtype("Army")
            .you_control()
    };
    CardDefinition::creature(
        THE_GREAT_GOBLIN,
        "The Great Goblin",
        "{1}{B/R}{B/R}",
        &["Goblin", "Noble"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Rule 122.6a: counters of any kind, put by you.
            Trigger::On(
                EventFilter::new(EventKind::CountersPut)
                    .object(goblin_orc_or_army(ObjectFilter::permanent()))
                    .by(Who::You),
            ),
            vec![TargetSpec::opponent()],
            Effect::damage(2, 0),
        )
        .with_text("Whenever you put one or more counters on a Goblin, Orc, or Army you control, The Great Goblin deals 2 damage to target opponent."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(goblin_orc_or_army(ObjectFilter::permanent()).other()),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
        )
        .with_text("Whenever another Goblin, Orc, or Army you control dies, exile the top card of your library. You may play it until the end of your next turn."),
    )
}
