use crate::helpers::*;
use crate::ids::STEWARD_OF_SOLIDARITY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Steward of Solidarity: {T}, Exert this creature: Create a 1/1 white Warrior creature token with vigilance. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEWARD_OF_SOLIDARITY,
        "Steward of Solidarity",
        "{1}{W}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::ExertThis],
            vec![],
            Effect::create_tokens(token("hou", token_ids::WARRIOR_1_1_WHITE_VIGILANCE), 1),
        )
        .with_text(
            "{T}, Exert this creature: Create a 1/1 white Warrior creature token with vigilance.",
        ),
    )
}
