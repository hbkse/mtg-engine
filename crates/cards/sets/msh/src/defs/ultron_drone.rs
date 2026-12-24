use crate::helpers::*;
use crate::ids::ULTRON_DRONE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Ultron Drone: Power-up — {6}: Put two +1/+1 counters on this creature and create a 2/2 colorless Robot Villain artifact creature token. (Activate each power-up ability only once. Reduce the cost by its mana cost if it entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ULTRON_DRONE, "Ultron Drone", "{3}", &["Robot", "Villain"], 2, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::power_up(
                vec![mana("{6}")],
                vec![],
                Effect::seq(vec![
                    Effect::plus_one_counters_on_self(2),
                    Effect::create_tokens(token("msh", token_ids::ROBOT_VILLAIN), 1),
                ]),
            )
            .with_text("Power-up — {6}: Put two +1/+1 counters on this creature and create a 2/2 colorless Robot Villain artifact creature token."),
        )
}
