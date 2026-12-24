use crate::helpers::*;
use crate::ids::WARDENS_OF_THE_CYCLE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Wardens of the Cycle: Morbid — At the beginning of your end step, if a creature died this turn, choose one — You gain 2 life; or you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARDENS_OF_THE_CYCLE,
        "Wardens of the Cycle",
        "{1}{B}{G}{G}",
        &["Elf", "Warlock"],
        3,
        4,
    )
    .with_ability(Ability::triggered_modal(
        Trigger::your_end_step(),
        Some(Condition::creature_died_this_turn()),
        vec![
            (vec![], Effect::gain_life(2)),
            (
                vec![],
                Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
            ),
        ],
        false,
    ).with_text("Morbid — At the beginning of your end step, if a creature died this turn, choose one —\n• You gain 2 life.\n• You draw a card and you lose 1 life."))
}
