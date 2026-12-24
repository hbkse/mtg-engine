use crate::helpers::*;
use crate::ids::CASAL_LURKWOOD_PATHFINDER_CASAL_PATHBREAKER_OWLBEAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Casal, Lurkwood Pathfinder: Vigilance
// When Casal enters, search your library for a Forest card, put it onto the battlefield tapped, then shuffle.
// Whenever Casal attacks, you may pay {1}{G}. If you do, transform her.
// Casal, Pathbreaker Owlbear: Vigilance, trample
// When this creature transforms into Casal, Pathbreaker Owlbear, other legendary creatures you control get +2/+2 and gain trample until end of turn.
// At the beginning of your upkeep, transform Casal.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CASAL_LURKWOOD_PATHFINDER_CASAL_PATHBREAKER_OWLBEAR,
        "Casal, Lurkwood Pathfinder",
        "{3}{G}",
        &["Tiefling", "Druid"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::search_library(
            ObjectFilter::card_in_library().subtype("Forest"),
            1,
            CardDestination::BattlefieldTapped,
        ))
        .with_text("When Casal enters, search your library for a Forest card, put it onto the battlefield tapped, then shuffle."),
    )
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana { mana: cost("{1}{G}"), life: 0 },
            then: Some(Box::new(Effect::Transform(Objects::This))),
            otherwise: None,
        })
            .with_text("Whenever Casal attacks, you may pay {1}{G}. If you do, transform her."),
    )
    .with_back_face(
        CardDefinition::creature(
            CASAL_LURKWOOD_PATHFINDER_CASAL_PATHBREAKER_OWLBEAR,
            "Casal, Pathbreaker Owlbear",
            "",
            &["Bird", "Bear"],
            6,
            6,
        )
        .legendary()
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::transforms_into_this(),
                vec![],
                pump_and_grant(
                    Objects::Matching(creatures_you_control().supertype(Supertype::Legendary).other()),
                    2,
                    2,
                    Keyword::Trample,
                ),
            )
            .with_text("When this creature transforms into Casal, Pathbreaker Owlbear, other legendary creatures you control get +2/+2 and gain trample until end of turn."),
        )
        .with_ability(
            Ability::triggered(Trigger::your_upkeep(), vec![], Effect::Transform(Objects::This))
                .with_text("At the beginning of your upkeep, transform Casal."),
        ),
    )
}
