use crate::helpers::*;
use crate::ids::TRICERATON_COMMANDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Triceraton Commander: Flying
// When this creature enters, create X 2/2 white Dinosaur Soldier creature tokens.
// Whenever this creature attacks, Dinosaurs you control other than this creature get +1/+1 and gain flying until end of turn.
pub fn card() -> CardDefinition {
    let other_dinosaurs = || creatures_you_control().subtype("Dinosaur").other();
    CardDefinition::creature(
        TRICERATON_COMMANDER,
        "Triceraton Commander",
        "{X}{X}{W}{W}",
        &["Dinosaur", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 107.3m: X is the X paid for the spell it was.
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("tmt", token_ids::DINOSAUR_SOLDIER)),
                count: Amount::X,
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("When this creature enters, create X 2/2 white Dinosaur Soldier creature tokens."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(other_dinosaurs()),
                    power: 1.into(),
                    toughness: 1.into(),
                },
                Effect::gain_keyword(Objects::Matching(other_dinosaurs()), Flying),
            ]),
        )
        .with_text("Whenever this creature attacks, Dinosaurs you control other than this creature get +1/+1 and gain flying until end of turn."),
    )
}
