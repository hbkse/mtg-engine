use crate::helpers::*;
use crate::ids::SERGEANT_AT_ARMS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Sergeant-at-Arms: Kicker {2}{W} (You may pay an additional {2}{W} as you cast this spell.)
// When this creature enters, if it was kicked, create two 1/1 white Soldier creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERGEANT_AT_ARMS,
        "Sergeant-at-Arms",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_ability(Ability::kicker("{2}{W}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::create_tokens(token("dom", token_ids::SOLDIER_1_1_WHITE), 2),
        )
        .with_text("When this creature enters, if it was kicked, create two 1/1 white Soldier creature tokens."),
    )
}
