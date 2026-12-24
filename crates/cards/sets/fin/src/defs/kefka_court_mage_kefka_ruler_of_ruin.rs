use crate::helpers::*;
use crate::ids::KEFKA_COURT_MAGE_KEFKA_RULER_OF_RUIN;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kefka, Court Mage: Whenever Kefka enters or attacks, each player discards a card. Then you draw a card for each card type among cards discarded this way.
// {8}: Each opponent sacrifices a permanent of their choice. Transform Kefka. Activate only as a sorcery.
// // Kefka, Ruler of Ruin: Flying
// Whenever an opponent loses life during your turn, you draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEFKA_COURT_MAGE_KEFKA_RULER_OF_RUIN,
        "Kefka, Court Mage",
        "{2}{U}{B}{R}",
        &["Human", "Wizard"],
        4,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(discard_for(1, PlayerRef::ThatPlayer)),
                },
                // Rule 608.2h: the card types among the cards discarded this way.
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::CardTypesAmongEvents {
                        event: EventFilter::new(EventKind::Discarded).object(ObjectFilter::in_zone(FilterZone::Any)),
                        window: Window::ThisResolution,
                    },
                },
            ]),
        )
        .with_text("Whenever Kefka enters or attacks, each player discards a card. Then you draw a card for each card type among cards discarded this way."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{8}")],
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::permanent(),
                    count: Amount::Fixed(1),
                },
                Effect::Transform(Objects::This),
            ]),
        )
        .with_text("{8}: Each opponent sacrifices a permanent of their choice. Transform Kefka. Activate only as a sorcery."),
    )
    .with_back_face(
        CardDefinition::creature(
            KEFKA_COURT_MAGE_KEFKA_RULER_OF_RUIN,
            "Kefka, Ruler of Ruin",
            "",
            &["Avatar", "Wizard"],
            5,
            7,
        )
        .legendary()
        .with_color_indicator(&[Color::Blue, Color::Black, Color::Red])
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::loses_life(Who::Opponent),
                Condition::YourTurn,
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::EventAmount,
                },
            )
            .with_text("Whenever an opponent loses life during your turn, you draw that many cards."),
        ),
    )
}
