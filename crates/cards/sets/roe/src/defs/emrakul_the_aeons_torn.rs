use crate::ids::EMRAKUL_THE_AEONS_TORN;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::*;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Emrakul, the Aeons Torn: This spell can't be countered.
// When you cast this spell, take an extra turn after this one.
// Flying, protection from spells that are one or more colors, annihilator 6
// When Emrakul is put into a graveyard from anywhere, its owner shuffles their graveyard into their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMRAKUL_THE_AEONS_TORN,
        "Emrakul, the Aeons Torn",
        "{15}",
        &["Eldrazi"],
        15,
        15,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::ExtraTurn {
                player: PlayerRef::Controller,
                rules: vec![],
            },
        )
        .with_text("When you cast this spell, take an extra turn after this one."),
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(ObjectFilter::spell().with(
        Predicate::ColorCount {
            min: Some(1),
            max: None,
        },
    )))
    .with_ability(Ability::annihilator(6))
    .with_ability(
        // Rule 113.6k: it triggers from the graveyard, from whatever zone
        // the card came; its owner shuffles their graveyard (itself included).
        Ability::triggered_from_graveyard(
            Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Any),
            None,
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::Controller,
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::Matching(
                        ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                    ),
                    position: LibraryPosition::Shuffled,
                }),
            },
        )
        .with_text("When Emrakul is put into a graveyard from anywhere, its owner shuffles their graveyard into their library."),
    )
}
