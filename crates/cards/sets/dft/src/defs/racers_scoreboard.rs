use crate::helpers::*;
use crate::ids::RACERS_SCOREBOARD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Racers' Scoreboard: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// When this artifact enters, draw two cards, then discard a card.
// Max speed — Spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RACERS_SCOREBOARD, "Racers' Scoreboard", "{4}")
        .with_ability(Ability::start_your_engines())
        .with_ability(
            Ability::when_enters(Effect::seq(vec![Effect::draw(2), discard(1)]))
                .with_text("When this artifact enters, draw two cards, then discard a card."),
        )
        .with_ability(Ability::max_speed(Ability::Static(
            StaticAbility::CostReduction {
                spells: ObjectFilter::spell(),
                amount: 1,
                per: None,
            },
        )))
}
