use crate::helpers::*;
use crate::ids::YARUS_ROAR_OF_THE_OLD_GODS;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, That};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::target::FilterZone;

// Yarus, Roar of the Old Gods: Other creatures you control have haste.
// Whenever one or more face-down creatures you control deal combat damage to a player, draw a card.
// Whenever a face-down creature you control dies, return it to the battlefield face down under its owner's control if it's a permanent card, then turn it face up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YARUS_ROAR_OF_THE_OLD_GODS,
        "Yarus, Roar of the Old Gods",
        "{2}{R}{G}",
        &["Centaur", "Druid"],
        4,
        4,
    )
    .with_supertype(Supertype::Legendary)
    .with_ability(Ability::grant(creatures_you_control().other(), Haste))
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(creatures_you_control().face_down(true)),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more face-down creatures you control deal combat damage to a player, draw a card."),
    )
    .with_ability(
        Ability::triggered(
            // Judged as it last existed: face down (603.10a).
            Trigger::dies(creatures_you_control().face_down(true)),
            vec![],
            Effect::when(
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: permanent_card(FilterZone::Graveyard),
                },
                Effect::seq(vec![
                    // Rules 110.2a, 708.2a: a plain face-down 2/2 (no ward).
                    Effect::PutOntoBattlefieldFaceDown {
                        what: Objects::Triggering,
                        face_down: FaceDown::Stated {
                            power: 2,
                            toughness: 2,
                            artifact: false,
                            subtype: None,
                        },
                        under: Some(PlayerRef::OwnerOf(That::Triggering)),
                        tapped: false,
                    }.named("entered"),
                    // Rule 708.8.
                    Effect::TurnFaceUp(Objects::named("entered")),
                ]),
            ),
        )
        .with_text("Whenever a face-down creature you control dies, return it to the battlefield face down under its owner's control if it's a permanent card, then turn it face up."),
    )
}
