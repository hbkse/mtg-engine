use crate::helpers::*;
use crate::ids::TEACHINGS_OF_THE_KIRIN_KIRIN_TOUCHED_OROCHI;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Teachings of the Kirin: (As this Saga enters and after your draw step, add a lore counter.)
// I — Mill three cards. Create a 1/1 colorless Spirit creature token.
// II — Put a +1/+1 counter on target creature you control.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Kirin-Touched Orochi: Whenever this creature attacks, choose one —
// • Exile target creature card from a graveyard. When you do, create a 1/1 colorless Spirit creature token.
// • Exile target noncreature card from a graveyard. When you do, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    let exiled = || Condition::AmountAtLeast {
        amount: Amount::named("exiled"),
        n: 1,
    };
    CardDefinition::saga(
        TEACHINGS_OF_THE_KIRIN_KIRIN_TOUCHED_OROCHI,
        "Teachings of the Kirin",
        "{1}{G}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
                Effect::create_tokens(token("neo", token_ids::SPIRIT_1_1_COLORLESS), 1),
            ]),
        )
        .with_text("I — Mill three cards. Create a 1/1 colorless Spirit creature token."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![TargetSpec::object(creatures_you_control())],
            plus_counter(0),
        )
        .with_text("II — Put a +1/+1 counter on target creature you control."),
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
            TEACHINGS_OF_THE_KIRIN_KIRIN_TOUCHED_OROCHI,
            "Kirin-Touched Orochi",
            "",
            &["Snake", "Monk"],
            1,
            1,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Green])
        .with_ability(
            Ability::triggered_modal(
                mtg_engine_core::ability::Trigger::this_attacks(),
                None,
                vec![
                    (
                        vec![TargetSpec::object(
                            ObjectFilter::card_in_graveyard()
                                .with_type(CardType::Creature),
                        )],
                        Effect::seq(vec![
                            Effect::exile(Objects::Target(0)).named("exiled"),
                            Effect::when(
                                exiled(),
                                Effect::ReflexiveTrigger {
                                    targets: vec![],
                                    effect: Box::new(Effect::create_tokens(
                                        token("neo", token_ids::SPIRIT_1_1_COLORLESS),
                                        1,
                                    )),
                                },
                            ),
                        ]),
                    ),
                    (
                        vec![TargetSpec::object(
                            ObjectFilter::card_in_graveyard()
                                .not_type(CardType::Creature),
                        )],
                        Effect::seq(vec![
                            Effect::exile(Objects::Target(0)).named("exiled"),
                            Effect::when(
                                exiled(),
                                Effect::ReflexiveTrigger {
                                    targets: vec![TargetSpec::object(creatures_you_control())],
                                    effect: Box::new(plus_counter(0)),
                                },
                            ),
                        ]),
                    ),
                ],
                false,
            )
            .with_text("Whenever this creature attacks, choose one —\n• Exile target creature card from a graveyard. When you do, create a 1/1 colorless Spirit creature token.\n• Exile target noncreature card from a graveyard. When you do, put a +1/+1 counter on target creature you control."),
        ),
    )
}
