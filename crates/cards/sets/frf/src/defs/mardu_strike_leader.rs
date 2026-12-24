use crate::helpers::*;
use crate::ids::MARDU_STRIKE_LEADER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mardu Strike Leader: Whenever this creature attacks, create a 2/1 black Warrior creature token.
// Dash {3}{B} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARDU_STRIKE_LEADER,
        "Mardu Strike Leader",
        "{2}{B}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::create_tokens(token("frf", token_ids::WARRIOR_2_1_BLACK), 1),
        )
        .with_text("Whenever this creature attacks, create a 2/1 black Warrior creature token."),
    )
    .dash("{3}{B}")
}
