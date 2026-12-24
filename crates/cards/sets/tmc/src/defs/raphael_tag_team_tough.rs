use crate::helpers::*;
use crate::ids::RAPHAEL_TAG_TEAM_TOUGH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Raphael, Tag Team Tough: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever Raphael deals combat damage to a player for the first time each turn, untap all attacking creatures. After this combat phase, there is an additional combat phase.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAPHAEL_TAG_TEAM_TOUGH,
        "Raphael, Tag Team Tough",
        "{4}{R}{R}",
        &["Mutant", "Ninja", "Turtle"],
        5,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::attached_self())
                    .with(EventPredicate::Combat(true))
                    .by(Who::Any)
                    .nth(1),
            ),
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(ObjectFilter::creature().attacking())),
                Effect::additional_combat_phase(),
            ]),
        )
        .with_text("Whenever Raphael deals combat damage to a player for the first time each turn, untap all attacking creatures. After this combat phase, there is an additional combat phase."),
    )
}
