use crate::ids::JACE_UNRAVELER_OF_SECRETS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jace, Unraveler of Secrets: +1: Scry 1, then draw a card.
// −2: Return target creature to its owner's hand.
// −8: You get an emblem with "Whenever an opponent casts their first spell each turn, counter that spell."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        JACE_UNRAVELER_OF_SECRETS,
        "Jace, Unraveler of Secrets",
        "{3}{U}{U}",
        "Jace",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(1, vec![], Effect::seq(vec![Effect::scry(1), Effect::draw(1)]))
            .with_text("+1: Scry 1, then draw a card."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("−2: Return target creature to its owner's hand."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::casts_nth(Who::Opponent, ObjectFilter::spell(), 1),
                    vec![],
                    Effect::counter(Objects::Triggering),
                )
                .with_text("Whenever an opponent casts their first spell each turn, counter that spell.")],
            },
        )
        .with_text("−8: You get an emblem with \"Whenever an opponent casts their first spell each turn, counter that spell.\""),
    )
}
