use crate::helpers::*;
use crate::ids::CONCEALING_CURTAINS_REVEALING_EYE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Concealing Curtains: Defender
// {2}{B}: Transform this creature. Activate only as a sorcery.
// // Revealing Eye: Menace
// When this creature transforms into Revealing Eye, target opponent reveals their hand. You may choose a nonland card from it. If you do, that player discards that card, then draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONCEALING_CURTAINS_REVEALING_EYE,
        "Concealing Curtains",
        "{B}",
        &["Wall"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(transform_ability(
        "{2}{B}",
        "{2}{B}: Transform this creature. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            CONCEALING_CURTAINS_REVEALING_EYE,
            "Revealing Eye",
            "",
            &["Eye", "Horror"],
            3,
            4,
        )
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::transforms_into_this(),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Target(0)),
                        filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Graveyard,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("taken"),
                            n: 1,
                        },
                        Effect::DrawCards {
                            player: PlayerRef::Target(0),
                            count: Amount::Fixed(1),
                        },
                    ),
                ]),
            )
            .with_text("When this creature transforms into Revealing Eye, target opponent reveals their hand. You may choose a nonland card from it. If you do, that player discards that card, then draws a card."),
        ),
    )
}
