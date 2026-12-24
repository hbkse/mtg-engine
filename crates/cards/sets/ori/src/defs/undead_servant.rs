use crate::helpers::*;
use crate::ids::UNDEAD_SERVANT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Undead Servant: When this creature enters, create a 2/2 black Zombie creature token for each card named Undead Servant in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDEAD_SERVANT,
        "Undead Servant",
        "{3}{B}",
        &["Zombie"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token("ori", token_ids::ZOMBIE_2_2_BLACK)),
            count: count(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .named("Undead Servant"),
            ),
            tapped: false,
            counters: vec![],
            attached_to: None,
        })
        .with_text("When this creature enters, create a 2/2 black Zombie creature token for each card named Undead Servant in your graveyard."),
    )
}
