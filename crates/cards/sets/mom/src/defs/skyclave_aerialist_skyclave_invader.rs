use crate::helpers::*;
use crate::ids::SKYCLAVE_AERIALIST_SKYCLAVE_INVADER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Skyclave Aerialist: Flying
// {4}{G/P}: Transform this creature. Activate only as a sorcery. ({G/P} can be paid with either {G} or 2 life.)
// // Skyclave Invader: Flying
// When this creature transforms into Skyclave Invader, look at the top card of your library. If it's a land card, you may put it onto the battlefield. If you don't put the card onto the battlefield, put it into your hand.
pub fn card() -> CardDefinition {
    let look = |filter: ObjectFilter, min: u32, destination: CardDestination| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::TopOfLibrary(1),
        filter,
        min,
        max: 1,
        destination,
        rest: RestDestination::Stay,
        together: vec![],
    };
    CardDefinition::creature(
        SKYCLAVE_AERIALIST_SKYCLAVE_INVADER,
        "Skyclave Aerialist",
        "{1}{U}",
        &["Merfolk", "Scout"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(transform_ability(
        "{4}{G/P}",
        "{4}{G/P}: Transform this creature. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            SKYCLAVE_AERIALIST_SKYCLAVE_INVADER,
            "Skyclave Invader",
            "",
            &["Phyrexian", "Merfolk", "Scout"],
            2,
            4,
        )
        .with_color_indicator(&[Color::Green, Color::Blue])
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::transforms_into_this(),
                vec![],
                Effect::seq(vec![
                    look(
                        ObjectFilter::card_in_library().with_type(CardType::Land),
                        0,
                        CardDestination::Battlefield,
                    ).named("taken"),
                    // Only the same card: nothing moved, so it's still on top.
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::named("taken"),
                            n: 0,
                        },
                        look(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
                    ),
                ]),
            )
            .with_text("When this creature transforms into Skyclave Invader, look at the top card of your library. If it's a land card, you may put it onto the battlefield. If you don't put the card onto the battlefield, put it into your hand."),
        ),
    )
}
