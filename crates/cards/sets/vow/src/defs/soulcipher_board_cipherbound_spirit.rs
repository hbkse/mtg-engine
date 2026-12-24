use crate::helpers::*;
use crate::ids::SOULCIPHER_BOARD_CIPHERBOUND_SPIRIT;
use mtg_engine_core::ability::{
    Ability, Cost, Keyword::Flying, Restriction, StaticAbility, Trigger,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Soulcipher Board: This artifact enters with three omen counters on it.
// {1}{U}, {T}: Look at the top two cards of your library. Put one of them into your graveyard.
// Whenever a creature card is put into your graveyard from anywhere, remove an omen counter from this artifact. Then if it has no omen counters on it, transform it.
// // Cipherbound Spirit: Flying
// This creature can block only creatures with flying.
// {3}{U}: Draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        SOULCIPHER_BOARD_CIPHERBOUND_SPIRIT,
        "Soulcipher Board",
        "{1}{U}",
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("omen"),
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(2),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{1}{U}, {T}: Look at the top two cards of your library. Put one of them into your graveyard."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::card_in_graveyard()
                    .represented_by_card()
                    .you_own()
                    .with_type(CardType::Creature),
                FilterZone::Any,
            ),
            vec![],
            Effect::seq(vec![
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: named("omen"),
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("omen")),
                        },
                        n: 0,
                    },
                    Effect::Transform(Objects::This),
                ),
            ]),
        )
        .with_text("Whenever a creature card is put into your graveyard from anywhere, remove an omen counter from this artifact. Then if it has no omen counters on it, transform it."),
    )
    .with_back_face(
        CardDefinition::creature(
            SOULCIPHER_BOARD_CIPHERBOUND_SPIRIT,
            "Cipherbound Spirit",
            "",
            &["Spirit"],
            3,
            2,
        )
        .with_color_indicator(&[Color::Blue])
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::can_block_only(
                ObjectFilter::creature().with_keyword(Flying),
            ),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{U}")],
                vec![],
                Effect::seq(vec![
                    Effect::draw(2),
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: Some(Amount::Fixed(1)),
                    },
                ]),
            )
            .with_text("{3}{U}: Draw two cards, then discard a card."),
        ),
    )
}
