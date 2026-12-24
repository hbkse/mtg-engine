use crate::helpers::*;
use crate::ids::TERISIARES_DEVASTATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Terisiare's Devastation: You lose X life and create X tapped Powerstone tokens. Then all creatures get -1/-1 until end of turn for each artifact you control. (The tokens are artifacts with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    let each_artifact = || Amount::Scaled(Box::new(artifacts_you_control()), -1);
    CardDefinition::sorcery(
        TERISIARES_DEVASTATION,
        "Terisiare's Devastation",
        "{X}{2}{B}{B}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("brc", token_ids::POWERSTONE),
                Amount::X,
            )
            .tapped(),
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: each_artifact(),
                toughness: each_artifact(),
            },
        ]),
    )
}
