use crate::helpers::*;
use crate::ids::NEZAHAL_PRIMAL_TIDE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Nezahal, Primal Tide: This spell can't be countered.
// You have no maximum hand size.
// Whenever an opponent casts a noncreature spell, draw a card.
// Discard three cards: Exile Nezahal. Return it to the battlefield tapped under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEZAHAL_PRIMAL_TIDE,
        "Nezahal, Primal Tide",
        "{5}{U}{U}",
        &["Elder", "Dinosaur"],
        7,
        7,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, noncreature_spell()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever an opponent casts a noncreature spell, draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard, Cost::DiscardCard, Cost::DiscardCard],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }),
            ]),
        )
        .with_text("Discard three cards: Exile Nezahal. Return it to the battlefield tapped under its owner's control at the beginning of the next end step."),
    )
}
