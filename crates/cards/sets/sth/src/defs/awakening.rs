use crate::ids::AWAKENING;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Awakening: At the beginning of each upkeep, untap all creatures and lands.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AWAKENING, "Awakening", "{2}{G}{G}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::Untap(Objects::Matching(
                ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Land]),
            )),
        )
        .with_text("At the beginning of each upkeep, untap all creatures and lands."),
    )
}
