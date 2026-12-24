use crate::helpers::*;
use crate::ids::HIRE_A_CREW;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hire a Crew: Create a 2/1 black Villain creature token with menace, then creatures you control get +1/+0 until end of turn. (A creature with menace can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(HIRE_A_CREW, "Hire a Crew", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("msh", token_ids::VILLAIN), 1),
            pump_team(1, 0),
        ]),
    )
}
