use crate::ids::GROWING_RANKS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Growing Ranks: At the beginning of your upkeep, populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GROWING_RANKS, "Growing Ranks", "{2}{G/W}{G/W}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            Effect::populate(),
        )
        .with_text("At the beginning of your upkeep, populate."),
    )
}
