use crate::helpers::*;
use crate::ids::THE_CYBER_CONTROLLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// The Cyber-Controller: When The Cyber-Controller enters, each opponent mills X cards. Put all creature cards milled this way onto the battlefield face down under your control. They're 2/2 Cyberman artifact creatures.
// Other artifact creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_CYBER_CONTROLLER,
        "The Cyber-Controller",
        "{X}{U}{U}{B}",
        &["Cyberman"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::EachOpponent,
                count: Amount::X,
            }
            .named("milled"),
            // Rule 701.17c: wherever they went, if it's public.
            Effect::PutOntoBattlefieldFaceDown {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .among(Objects::named("milled")),
                ),
                // Rule 708.2.
                face_down: FaceDown::stated_artifact(2, 2, Some("Cyberman")),
                under: None,
                tapped: false,
            },
        ]))
        .with_text("When The Cyber-Controller enters, each opponent mills X cards. Put all creature cards milled this way onto the battlefield face down under your control. They're 2/2 Cyberman artifact creatures."),
    )
    .with_ability(Ability::anthem(
        creatures_you_control()
            .with(Predicate::Type(vec![CardType::Artifact]))
            .other(),
        1,
        1,
    ))
}
