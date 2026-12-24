use crate::ids::TWINBLADE_ASSASSINS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Twinblade Assassins: At the beginning of your end step, if a creature died this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWINBLADE_ASSASSINS,
        "Twinblade Assassins",
        "{3}{B}{G}",
        &["Elf", "Assassin"],
        5,
        4,
    )
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::creature_died_this_turn(),
            vec![],
            Effect::draw(1),
        )
        .with_text("At the beginning of your end step, if a creature died this turn, draw a card."),
    )
}
