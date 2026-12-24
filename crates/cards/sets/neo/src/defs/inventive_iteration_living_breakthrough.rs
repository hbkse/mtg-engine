use crate::ids::INVENTIVE_ITERATION_LIVING_BREAKTHROUGH;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Inventive Iteration: (As this Saga enters and after your draw step, add a lore counter.)
// I — Return up to one target creature or planeswalker to its owner's hand.
// II — Return an artifact card from your graveyard to your hand. If you can't, draw a card.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Living Breakthrough: Flying
// Whenever you cast a spell, your opponents can't cast spells with the same mana value as that spell until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        INVENTIVE_ITERATION_LIVING_BREAKTHROUGH,
        "Inventive Iteration",
        "{3}{U}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![
                TargetSpec::object(ObjectFilter::creature().with_type(CardType::Planeswalker))
                    .up_to(Amount::Fixed(1)),
            ],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("I — Return up to one target creature or planeswalker to its owner's hand."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::GraveyardOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_graveyard().with_type(CardType::Artifact),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("taken"),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("taken"),
                        n: 0,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("II — Return an artifact card from your graveyard to your hand. If you can't, draw a card."),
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
            INVENTIVE_ITERATION_LIVING_BREAKTHROUGH,
            "Living Breakthrough",
            "",
            &["Moonfolk"],
            3,
            3,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Blue])
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            // Rules 608.2h / 611.2c:
            // its mana value is fixed as the effect begins; 113.1b: each
            // opponent gets the "can't cast" ability, until the controller's
            // next turn (611.2a).
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell()),
                vec![],
                Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                    PlayerRef::EachOpponent,
                    StaticAbility::CantCast {
                        spells: ObjectFilter::spell().mana_value_amount(Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::ManaValue,
                        }),
                        casters: Who::You,
                    },
                ))),
            )
            .with_text("Whenever you cast a spell, your opponents can't cast spells with the same mana value as that spell until your next turn."),
        ),
    )
}
