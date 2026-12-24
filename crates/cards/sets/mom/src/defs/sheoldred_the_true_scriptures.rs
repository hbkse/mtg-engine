use crate::helpers::*;
use crate::ids::SHEOLDRED_THE_TRUE_SCRIPTURES;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Sheoldred: Menace
// When Sheoldred enters, each opponent sacrifices a nontoken creature or planeswalker of their choice.
// {4}{B}: Exile Sheoldred, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery and only if an opponent has eight or more cards in their graveyard.
// // The True Scriptures: (As this Saga enters and after your draw step, add a lore counter.)
// I — For each opponent, destroy up to one target creature or planeswalker that player controls.
// II — Each opponent discards three cards, then mills three cards.
// III — Put all creature cards from all graveyards onto the battlefield under your control. Exile this Saga, then return it to the battlefield (front face up).
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHEOLDRED_THE_TRUE_SCRIPTURES,
        "Sheoldred",
        "{3}{B}{B}",
        &["Phyrexian", "Praetor"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_enters(Effect::PlayerSacrifices {
            player: PlayerRef::EachOpponent,
            filter: ObjectFilter::permanent()
                .with(Predicate::Type(vec![CardType::Creature, CardType::Planeswalker]))
                .token(false),
            count: Amount::Fixed(1),
        })
        .with_text("When Sheoldred enters, each opponent sacrifices a nontoken creature or planeswalker of their choice."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            condition: Some(opponent_has_eight_in_graveyard()),
            ..ActivatedAbility::new(
                vec![mana("{4}{B}")],
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::This).named("exiled"),
                    Effect::put_onto_battlefield_transformed(
                        Objects::named("exiled"),
                        PlayerRef::OwnerOfThis,
                        None,
                    ),
                ]),
            )
        })
        .with_text("{4}{B}: Exile Sheoldred, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery and only if an opponent has eight or more cards in their graveyard."),
    )
    .with_back_face(
        CardDefinition::saga(
            SHEOLDRED_THE_TRUE_SCRIPTURES,
            "The True Scriptures",
            "",
        )
        .with_color_indicator(&[Color::Black])
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::creature_or_planeswalker()
                    .opponent_controls()
                    .one_per_controller()],
                Effect::Destroy(Objects::EachTarget),
            )
            .with_text("I — For each opponent, destroy up to one target creature or planeswalker that player controls."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::seq(vec![
                        discard_for(3, PlayerRef::ThatPlayer),
                        Effect::Mill {
                            player: PlayerRef::ThatPlayer,
                            count: Amount::Fixed(3),
                        },
                    ])),
                },
            )
            .with_text("II — Each opponent discards three cards, then mills three cards."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::Matching(
                            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                        ),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: Some(PlayerRef::Controller),
                        attached_to: None,
                    },
                    // Rule 712.11: it returns front face up.
                    Effect::exile(Objects::This).named("exiled"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            )
            .with_text("III — Put all creature cards from all graveyards onto the battlefield under your control. Exile this Saga, then return it to the battlefield (front face up)."),
        ),
    )
}
