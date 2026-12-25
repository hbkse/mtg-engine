use crate::helpers::*;
use crate::ids::NIGHT_SHIFT_OF_THE_LIVING_DEAD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::mechanics::dice::RollChange;

// Night Shift of the Living Dead: After you roll a die, you may pay 1 life. If you do, increase or decrease the result by 1. Do this only once each turn.
// Whenever you roll a 6, create a 2/2 black Zombie Employee creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        NIGHT_SHIFT_OF_THE_LIVING_DEAD,
        "Night Shift of the Living Dead",
        "{3}{B}",
    )
    // Rules 706.2a-b.
    .with_ability(Ability::Static(StaticAbility::ChangesRolls {
        sides: None,
        change: RollChange::IncreaseOrDecrease(1),
        cost: Some(Cost::PayLife(1)),
        once_each_turn: true,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::rolls_a_die(
                Who::You,
                vec![
                    EventPredicate::AmountAtLeast(6),
                    EventPredicate::AmountAtMost(6),
                ],
            ),
            vec![],
            Effect::create_tokens(token("unf", token_ids::ZOMBIE_EMPLOYEE), 1),
        )
        .with_text("Whenever you roll a 6, create a 2/2 black Zombie Employee creature token."),
    )
}
