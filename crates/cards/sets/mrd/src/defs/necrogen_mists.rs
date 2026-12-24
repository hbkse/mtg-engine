use crate::helpers::*;
use crate::ids::NECROGEN_MISTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::turn::Step;

// Necrogen Mists: At the beginning of each player's upkeep, that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NECROGEN_MISTS, "Necrogen Mists", "{2}{B}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            discard_for(1, PlayerRef::Triggering),
        )
        .with_text("At the beginning of each player's upkeep, that player discards a card."),
    )
}
