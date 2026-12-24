use crate::ids::SIGILED_SKINK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sigiled Skink: Whenever this creature attacks, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIGILED_SKINK, "Sigiled Skink", "{1}{R}", &["Lizard"], 2, 1)
        .with_ability(
            Ability::triggered(Trigger::this_attacks(), vec![], Effect::scry(1))
                .with_text("Whenever this creature attacks, scry 1."),
        )
}
