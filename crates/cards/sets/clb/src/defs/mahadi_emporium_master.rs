use crate::helpers::*;
use crate::ids::MAHADI_EMPORIUM_MASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Mahadi, Emporium Master: At the beginning of your end step, create a Treasure token for each creature that died this turn. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAHADI_EMPORIUM_MASTER, "Mahadi, Emporium Master", "{1}{B}{R}", &["Devil"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("clb", token_ids::TREASURE),
                    Amount::creatures_died_this_turn(),
                ),
            )
            .with_text("At the beginning of your end step, create a Treasure token for each creature that died this turn."),
        )
}
