use crate::helpers::*;
use crate::ids::FLOURISHING_HUNTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Flourishing Hunter: When this creature enters, you gain life equal to the greatest toughness among other creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLOURISHING_HUNTER, "Flourishing Hunter", "{4}{G}{G}", &["Wolf", "Spirit"], 6, 6).with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control().other()),
                what: Aggregate::GreatestToughness,
            },
        })
        .with_text("When this creature enters, you gain life equal to the greatest toughness among other creatures you control."),
    )
}
