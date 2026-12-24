use crate::helpers::*;
use crate::ids::SKIRSDAG_HIGH_PRIEST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use crate::token_ids;

// Skirsdag High Priest: Morbid — {T}, Tap two untapped creatures you control: Create a 5/5 black Demon creature token with flying. Activate only if a creature died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKIRSDAG_HIGH_PRIEST, "Skirsdag High Priest", "{1}{B}", &["Human", "Cleric"], 1, 2)
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::creature_died_this_turn()),
                ..ActivatedAbility::new(
                    vec![
                        Cost::Tap,
                        Cost::tap_matching(creatures_you_control(), 2),
                    ],
                    vec![],
                    Effect::create_tokens(token("isd", token_ids::DEMON_5_5_BLACK), 1),
                )
            })
            .with_text("Morbid — {T}, Tap two untapped creatures you control: Create a 5/5 black Demon creature token with flying. Activate only if a creature died this turn."),
        )
}
