use crate::helpers::*;
use crate::ids::INVASION_OF_ERGAMON_TRUGA_CLIFFCHARGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Invasion of Ergamon: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, create a Treasure token. Then you may discard a card. If you do, draw a card.
// // Truga Cliffcharger: Trample
// When this creature enters, you may discard a card. If you do, search your library for a land or battle card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_ERGAMON_TRUGA_CLIFFCHARGER,
        "Invasion of Ergamon",
        "{R}{G}",
        &["Siege"],
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::create_tokens(token("mom", token_ids::TREASURE), 1),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        ]))
        .with_text("When this Siege enters, create a Treasure token. Then you may discard a card. If you do, draw a card."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_ERGAMON_TRUGA_CLIFFCHARGER,
            "Truga Cliffcharger",
            "",
            &["Rhino"],
            3,
            4,
        )
        .with_color_indicator(&[Color::Red, Color::Green])
        .with_keywords(&[Trample])
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().any_type(&[CardType::Land, CardType::Battle]),
                    1,
                    CardDestination::Hand,
                ))),
                otherwise: None,
            })
            .with_text("When this creature enters, you may discard a card. If you do, search your library for a land or battle card, reveal it, put it into your hand, then shuffle."),
        ),
    )
}
