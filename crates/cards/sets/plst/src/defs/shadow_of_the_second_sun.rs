use crate::ids::SHADOW_OF_THE_SECOND_SUN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::turn::Step;

// Shadow of the Second Sun: Enchant player
// At the beginning of each of enchanted player's postcombat main phases, there is an additional beginning phase after this phase. (The end step happens after the added untap, upkeep, and draw steps.)
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        SHADOW_OF_THE_SECOND_SUN,
        "Shadow of the Second Sun",
        "{4}{U}{U}",
        ControllerFilter::Any,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::PostcombatMain, PlayerRef::EnchantedPlayer),
            vec![],
            Effect::AdditionalBeginningPhase,
        )
        .with_text("At the beginning of each of enchanted player's postcombat main phases, there is an additional beginning phase after this phase."),
    )
}
