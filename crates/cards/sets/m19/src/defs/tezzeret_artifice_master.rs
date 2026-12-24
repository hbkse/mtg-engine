use crate::helpers::*;
use crate::ids::TEZZERET_ARTIFICE_MASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Tezzeret, Artifice Master: +1: Create a 1/1 colorless Thopter artifact creature token with flying.
// 0: Draw a card. If you control three or more artifacts, draw two cards instead.
// −9: You get an emblem with "At the beginning of your end step, search your library for a permanent card, put it onto the battlefield, then shuffle."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TEZZERET_ARTIFICE_MASTER,
        "Tezzeret, Artifice Master",
        "{3}{U}{U}",
        "Tezzeret",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::create_tokens(token("m19", token_ids::THOPTER_1_1_COLORLESS), 1),
        )
        .with_text("+1: Create a 1/1 colorless Thopter artifact creature token with flying."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::if_else(
                control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 3),
                Effect::draw(2),
                Effect::draw(1),
            ),
        )
        .with_text("0: Draw a card. If you control three or more artifacts, draw two cards instead."),
    )
    .with_ability(
        Ability::loyalty(
            -9,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::your_end_step(),
                    vec![],
                    Effect::Search {
                        shuffle: true,
                        filter: permanent_card(FilterZone::Library),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::Battlefield,
                    },
                )
                .with_text("At the beginning of your end step, search your library for a permanent card, put it onto the battlefield, then shuffle.")],
            },
        )
        .with_text("−9: You get an emblem with \"At the beginning of your end step, search your library for a permanent card, put it onto the battlefield, then shuffle.\""),
    )
}
