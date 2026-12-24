use crate::helpers::*;
use crate::ids::BUCKNARDS_EVERFULL_PURSE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Bucknard's Everfull Purse: {1}, {T}: Roll a d4 and create a number of Treasure tokens equal to the result. The player to your right gains control of this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BUCKNARDS_EVERFULL_PURSE, "Bucknard's Everfull Purse", "{2}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::roll_die(4, vec![]).named("result"),
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("afr", token_ids::TREASURE),
                        Amount::named("result"),
                    ),
                    // In a two-player game the other player is on your right.
                    Effect::GainControl {
                        what: Objects::This,
                        player: PlayerRef::EachOpponent,
                        until_end_of_turn: false,
                    },
                ]),
            )
            .with_text("{1}, {T}: Roll a d4 and create a number of Treasure tokens equal to the result. The player to your right gains control of this artifact."),
        )
}
