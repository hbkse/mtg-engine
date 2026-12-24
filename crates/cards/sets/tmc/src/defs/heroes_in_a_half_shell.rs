use crate::helpers::*;
use crate::ids::HEROES_IN_A_HALF_SHELL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Heroes in a Half Shell: Vigilance, menace, trample, haste
// Whenever one or more Mutants, Ninjas, and/or Turtles you control deal combat damage to a player, put a +1/+1 counter on each of those creatures and draw a card.
pub fn card() -> CardDefinition {
    let heroes = ObjectFilter::permanent()
        .you_control()
        .subtype("Mutant")
        .subtype("Ninja")
        .subtype("Turtle");
    CardDefinition::creature(HEROES_IN_A_HALF_SHELL, "Heroes in a Half Shell", "{W}{U}{B}{R}{G}", &["Mutant", "Ninja", "Turtle"], 5, 5)
        .legendary()
        .with_keywords(&[
            Keyword::Vigilance,
            Keyword::Menace,
            Keyword::Trample,
            Keyword::Haste,
        ])
        .with_ability(
            Ability::triggered(
                // Rule 603.2c: those that dealt it are "them".
                Trigger::On(
                    EventFilter::new(EventKind::RecipientDealtDamage)
                        .by(Who::Any)
                        .with(EventPredicate::Combat(true))
                        .source(heroes),
                ),
                vec![],
                Effect::seq(vec![
                    plus_one_counter_on(Objects::named("them")),
                    Effect::draw(1),
                ]),
            )
            .with_text("Whenever one or more Mutants, Ninjas, and/or Turtles you control deal combat damage to a player, put a +1/+1 counter on each of those creatures and draw a card."),
        )
}
