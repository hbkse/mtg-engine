use crate::helpers::*;
use crate::ids::TEFERI_HERO_OF_DOMINARIA;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Teferi, Hero of Dominaria: +1: Draw a card. At the beginning of the next end step, untap up to two lands.
// −3: Put target nonland permanent into its owner's library third from the top.
// −8: You get an emblem with "Whenever you draw a card, exile target permanent an opponent controls."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TEFERI_HERO_OF_DOMINARIA,
        "Teferi, Hero of Dominaria",
        "{3}{W}{U}",
        "Teferi",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                at_next_end_step(Effect::UntapUpTo {
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                    max: 2,
                }),
            ]),
        )
        .with_text("+1: Draw a card. At the beginning of the next end step, untap up to two lands."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(nonland_permanent())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::NthFromTop(3),
            },
        )
        .with_text("−3: Put target nonland permanent into its owner's library third from the top."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::draws(Who::You, None),
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().opponent_controls(),
                    )],
                    Effect::exile(Objects::Target(0)),
                )
                .with_text("Whenever you draw a card, exile target permanent an opponent controls.")],
            },
        )
        .with_text("−8: You get an emblem with \"Whenever you draw a card, exile target permanent an opponent controls.\""),
    )
}
