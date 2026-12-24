use crate::ids::MYSTIC_BARRIER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Mystic Barrier: When this enchantment enters and at the beginning of your upkeep, choose left or right.
// Each player may attack only the nearest opponent in the last chosen direction and planeswalkers controlled by that opponent.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MYSTIC_BARRIER, "Mystic Barrier", "{4}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::your_upkeep()]),
                vec![],
                Effect::ChooseDirection,
            )
            .with_text("When this enchantment enters and at the beginning of your upkeep, choose left or right."),
        )
        // Rule 508.1c. "Attack ... with creatures they control" (the ruling).
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature(),
            restriction: Restriction::AttacksOnlyInChosenDirection,
        }))
}
