use crate::helpers::*;
use crate::ids::GARLAND_KNIGHT_OF_CORNELIA_CHAOS_THE_ENDLESS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::Color;

// Garland, Knight of Cornelia: Whenever you cast a noncreature spell, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// {3}{B}{B}{R}{R}: Return this card from your graveyard to the battlefield transformed. Activate only as a sorcery.
// // Chaos, the Endless: Flying
// When Chaos dies, put it on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARLAND_KNIGHT_OF_CORNELIA_CHAOS_THE_ENDLESS,
        "Garland, Knight of Cornelia",
        "{B}{R}",
        &["Human", "Knight"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::surveil(1),
        )
        .with_text("Whenever you cast a noncreature spell, surveil 1."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![mana("{3}{B}{B}{R}{R}")],
                vec![],
                // Rule 712.11a: it returns with its back face up.
                Effect::PutOntoBattlefieldTransformed(Objects::This),
            )
        })
        .with_text("{3}{B}{B}{R}{R}: Return this card from your graveyard to the battlefield transformed. Activate only as a sorcery."),
    )
    .with_back_face(
        CardDefinition::creature(
            GARLAND_KNIGHT_OF_CORNELIA_CHAOS_THE_ENDLESS,
            "Chaos, the Endless",
            "",
            &["Demon"],
            5,
            5,
        )
        .legendary()
        .with_color_indicator(&[Color::Black, Color::Red])
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_dies(Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Bottom,
            })
            .with_text("When Chaos dies, put it on the bottom of its owner's library."),
        ),
    )
}
