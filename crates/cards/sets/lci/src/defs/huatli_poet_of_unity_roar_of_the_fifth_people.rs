use crate::helpers::*;
use crate::ids::HUATLI_POET_OF_UNITY_ROAR_OF_THE_FIFTH_PEOPLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Huatli, Poet of Unity: When Huatli enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// {3}{R/W}{R/W}: Exile Huatli, then return her to the battlefield transformed under her owner's control. Activate only as a sorcery.
// // Roar of the Fifth People: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — Create two 3/3 green Dinosaur creature tokens.
// II — This Saga gains "Creatures you control have '{T}: Add {R}, {G}, or {W}.'"
// III — Search your library for a Dinosaur card, reveal it, put it into your hand, then shuffle.
// IV — Dinosaurs you control gain double strike and trample until end of turn.
pub fn card() -> CardDefinition {
    let dinosaurs = || ObjectFilter::permanent().subtype("Dinosaur").you_control();
    CardDefinition::creature(
        HUATLI_POET_OF_UNITY_ROAR_OF_THE_FIFTH_PEOPLE,
        "Huatli, Poet of Unity",
        "{2}{G}",
        &["Human", "Warrior", "Bard"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::search_library(
            ObjectFilter::basic_land_card_in_library(),
            1,
            CardDestination::Hand,
        ))
        .with_text("When Huatli enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{3}{R/W}{R/W}")],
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
        .with_text("{3}{R/W}{R/W}: Exile Huatli, then return her to the battlefield transformed under her owner's control. Activate only as a sorcery."),
    )
    .with_back_face(
        CardDefinition::saga(
            HUATLI_POET_OF_UNITY_ROAR_OF_THE_FIFTH_PEOPLE,
            "Roar of the Fifth People",
            "",
        )
        .with_color_indicator(&[Color::Green, Color::Red, Color::White])
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_tokens(token("lci", token_ids::DINOSAUR_3_3_GREEN), 2),
            )
            .with_text("I — Create two 3/3 green Dinosaur creature tokens."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                // Rule 611.2a: no duration, so the Saga keeps it.
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Static(
                        StaticAbility::GrantAbility {
                            filter: creatures_you_control(),
                            ability: Box::new(Ability::tap_for_mana_of_choice(&[
                                ManaType::Red,
                                ManaType::Green,
                                ManaType::White,
                            ])),
                        },
                    ))),
                    until_end_of_turn: false,
                },
            )
            .with_text("II — This Saga gains \"Creatures you control have '{T}: Add {R}, {G}, or {W}.'\""),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Dinosaur"),
                    1,
                    CardDestination::Hand,
                ),
            )
            .with_text("III — Search your library for a Dinosaur card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::chapter(
                &[4],
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Matching(dinosaurs()), Keyword::DoubleStrike),
                    Effect::gain_keyword(Objects::Matching(dinosaurs()), Keyword::Trample),
                ]),
            )
            .with_text("IV — Dinosaurs you control gain double strike and trample until end of turn."),
        ),
    )
}
