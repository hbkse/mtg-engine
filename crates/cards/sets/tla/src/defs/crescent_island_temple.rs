use crate::helpers::*;
use crate::ids::CRESCENT_ISLAND_TEMPLE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Crescent Island Temple: When Crescent Island Temple enters, for each Shrine you control, create a 1/1 red Monk creature token with prowess. (Whenever you cast a noncreature spell, it gets +1/+1 until end of turn.)
// Whenever another Shrine you control enters, create a 1/1 red Monk creature token with prowess.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CRESCENT_ISLAND_TEMPLE, "Crescent Island Temple", "{3}{R}")
        .legendary()
        .with_subtypes(&["Shrine"])
        .with_ability(
            Ability::when_enters(Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("tla", token_ids::MONK_1_1_RED)),
                count: shrines_you_control(),
                tapped: false,
                counters: vec![],
                attached_to: None,
            })
            .with_text("When Crescent Island Temple enters, for each Shrine you control, create a 1/1 red Monk creature token with prowess."),
        )
        .with_ability(
            Ability::triggered(
                another_shrine_enters(),
                vec![],
                Effect::create_tokens(token("tla", token_ids::MONK_1_1_RED), 1),
            )
            .with_text("Whenever another Shrine you control enters, create a 1/1 red Monk creature token with prowess."),
        )
}
