use crate::helpers::*;
use crate::ids::THE_LONG_REACH_OF_NIGHT_ANIMUS_OF_NIGHTS_REACH;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// The Long Reach of Night: (As this Saga enters and after your draw step, add a lore counter.)
// I, II — Each opponent sacrifices a creature of their choice unless they discard a card.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Animus of Night's Reach: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of creature cards in defending player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        THE_LONG_REACH_OF_NIGHT_ANIMUS_OF_NIGHTS_REACH,
        "The Long Reach of Night",
        "{3}{B}",
    )
    .with_ability(
        Ability::chapter(
            &[1, 2],
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::ThatPlayer,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: None,
                    otherwise: Some(Box::new(Effect::PlayerSacrifices {
                        player: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(1),
                    })),
                }),
            },
        )
        .with_text("I, II — Each opponent sacrifices a creature of their choice unless they discard a card."),
    )
    .with_ability(
        // Rule 712.11a: it returns with its back face up.
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
            ]),
        )
        .with_text("III — Exile this Saga, then return it to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::creature(
            THE_LONG_REACH_OF_NIGHT_ANIMUS_OF_NIGHTS_REACH,
            "Animus of Night's Reach",
            "",
            &["Spirit"],
            0,
            4,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Menace])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: count(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .owned_by(ControllerFilter::DefendingPlayer),
                    ),
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of creature cards in defending player's graveyard."),
        ),
    )
}
