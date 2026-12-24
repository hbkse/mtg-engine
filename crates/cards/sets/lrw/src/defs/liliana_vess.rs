use crate::helpers::*;
use crate::ids::LILIANA_VESS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Liliana Vess: +1: Target player discards a card.
// −2: Search your library for a card, then shuffle and put that card on top.
// −8: Put all creature cards from all graveyards onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(LILIANA_VESS, "Liliana Vess", "{3}{B}{B}", "Liliana", 5)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::player()],
                discard_for(1, PlayerRef::Target(0)),
            )
            .with_text("+1: Target player discards a card."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![],
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library(),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::TopOfLibrary,
                },
            )
            .with_text("−2: Search your library for a card, then shuffle and put that card on top."),
        )
        .with_ability(
            Ability::loyalty(
                -8,
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(ObjectFilter::card_in_graveyard().with_type(Creature)),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            )
            .with_text("−8: Put all creature cards from all graveyards onto the battlefield under your control."),
        )
}
