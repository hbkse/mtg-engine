use crate::helpers::*;
use crate::ids::INVASION_OF_NEW_PHYREXIA_TEFERI_AKOSA_OF_ZHALFIR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Invasion of New Phyrexia: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, create X 2/2 white and blue Knight creature tokens with vigilance.
// // Teferi Akosa of Zhalfir: +1: Draw two cards. Then discard two cards unless you discard a creature card.
// −2: You get an emblem with "Knights you control get +1/+0 and have ward {1}."
// −3: Tap any number of untapped creatures you control. When you do, shuffle target nonland permanent an opponent controls with mana value X or less into its owner's library, where X is the number of creatures tapped this way.
pub fn card() -> CardDefinition {
    let knights = || ObjectFilter::permanent().subtype("Knight").you_control();
    CardDefinition::battle(
        INVASION_OF_NEW_PHYREXIA_TEFERI_AKOSA_OF_ZHALFIR,
        "Invasion of New Phyrexia",
        "{X}{W}{U}",
        &["Siege"],
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("mom", token_ids::KNIGHT_2_2_WHITE_BLUE),
            Amount::X,
        ))
        .with_text("When this Siege enters, create X 2/2 white and blue Knight creature tokens with vigilance."),
    )
    .with_back_face(
        CardDefinition::planeswalker(
            INVASION_OF_NEW_PHYREXIA_TEFERI_AKOSA_OF_ZHALFIR,
            "Teferi Akosa of Zhalfir",
            "",
            "Teferi",
            4,
        )
        .legendary()
        .with_color_indicator(&[Color::White, Color::Blue])
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![
                    Effect::draw(2),
                    // "Then discard two cards unless you discard a creature
                    // card".
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::DiscardMatching {
                            filter: ObjectFilter::card_in_hand()
                                .you_own()
                                .with_type(CardType::Creature),
                        },
                        then: None,
                        otherwise: Some(Box::new(discard_for(2, PlayerRef::Controller))),
                    },
                ]),
            )
            .with_text("+1: Draw two cards. Then discard two cards unless you discard a creature card."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![],
                Effect::CreateEmblem {
                    abilities: vec![
                        Ability::anthem(knights(), 1, 0),
                        Ability::Static(StaticAbility::GrantAbility {
                            filter: knights(),
                            ability: Box::new(Ability::ward("{1}", 0)),
                        }),
                    ],
                    player: PlayerRef::Controller,
                },
            )
            .with_text("−2: You get an emblem with \"Knights you control get +1/+0 and have ward {1}.\""),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![],
                Effect::seq(vec![
                    Effect::TapAnyNumber {
                        filter: creatures_you_control().tapped(false),
                    }.named("tapped"),
                    Effect::SetX(Amount::named("tapped")),
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            nonland_permanent()
                                .opponent_controls()
                                .max_mana_value_amount(Amount::X),
                        )],
                        effect: Box::new(Effect::PutIntoLibrary {
                            what: Objects::Target(0),
                            position: mtg_engine_core::effect::LibraryPosition::Shuffled,
                        }),
                    },
                ]),
            )
            .with_text("−3: Tap any number of untapped creatures you control. When you do, shuffle target nonland permanent an opponent controls with mana value X or less into its owner's library, where X is the number of creatures tapped this way."),
        ),
    )
}
