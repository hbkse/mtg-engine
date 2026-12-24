use crate::helpers::*;
use crate::ids::MACO_STRIKE_TEAM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// MACO Strike Team: Whenever a creature you control becomes the target of a spell or ability an opponent controls, create a tapped 1/1 red Officer creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MACO_STRIKE_TEAM,
        "MACO Strike Team",
        "{G}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::targeted(creatures_you_control(), Who::Opponent),
            vec![],
            Effect::create_tokens(token("trk", token_ids::OFFICER), 1).tapped(),
        )
        .with_text("Whenever a creature you control becomes the target of a spell or ability an opponent controls, create a tapped 1/1 red Officer creature token."),
    )
}
