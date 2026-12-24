use crate::helpers::*;
use crate::ids::NEZUMI_FREEWHEELER_HIDEOUS_FLESHWHEELER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nezumi Freewheeler: Menace
// When this creature enters, each player mills three cards. (To mill three cards, a player puts the top three cards of their library into their graveyard.)
// {5}{W/P}: Transform this creature. Activate only as a sorcery. ({W/P} can be paid with either {W} or 2 life.)
// // Hideous Fleshwheeler: Menace (This creature can't be blocked except by two or more creatures.)
// When this creature transforms into Hideous Fleshwheeler, put target permanent card with mana value 2 or less from a graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEZUMI_FREEWHEELER_HIDEOUS_FLESHWHEELER,
        "Nezumi Freewheeler",
        "{3}{B}",
        &["Rat", "Samurai"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::EachPlayer,
            count: Amount::Fixed(3),
        })
        .with_text("When this creature enters, each player mills three cards."),
    )
    .with_ability(transform_ability(
        "{5}{W/P}",
        "{5}{W/P}: Transform this creature. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            NEZUMI_FREEWHEELER_HIDEOUS_FLESHWHEELER,
            "Hideous Fleshwheeler",
            "",
            &["Phyrexian", "Rat"],
            4,
            5,
        )
        .with_color_indicator(&[Color::Black, Color::White])
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::transforms_into_this(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .any_type(&[
                            CardType::Artifact,
                            CardType::Battle,
                            CardType::Creature,
                            CardType::Enchantment,
                            CardType::Land,
                            CardType::Planeswalker,
                        ])
                        .max_mana_value(2),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("When this creature transforms into Hideous Fleshwheeler, put target permanent card with mana value 2 or less from a graveyard onto the battlefield under your control."),
        ),
    )
}
