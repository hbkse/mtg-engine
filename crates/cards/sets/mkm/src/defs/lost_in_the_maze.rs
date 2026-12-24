use crate::helpers::{put_counters, stun};
use crate::ids::LOST_IN_THE_MAZE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lost in the Maze: Flash
// When this enchantment enters, tap X target creatures. Put a stun counter on each of those creatures you don't control. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Tapped creatures you control have hexproof.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LOST_IN_THE_MAZE, "Lost in the Maze", "{X}{U}{U}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().exactly(Amount::X)],
                Effect::seq(vec![
                    Effect::Tap(Objects::EachTarget),
                    put_counters(
                        Objects::Matching(ObjectFilter::creature().among_targets().opponent_controls()),
                        stun(),
                        1,
                    ),
                ]),
            )
            .with_text("When this enchantment enters, tap X target creatures. Put a stun counter on each of those creatures you don't control."),
        )
        .with_ability(Ability::grant(
            ObjectFilter::creature().you_control().tapped(true),
            Keyword::Hexproof,
        ))
}
