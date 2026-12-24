use crate::helpers::*;
use crate::ids::MOLTEN_COLLAPSE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Molten Collapse: Choose one. If you descended this turn, you may choose both instead. (You descended if a permanent card was put into your graveyard from anywhere.)
// • Destroy target creature or planeswalker.
// • Destroy target noncreature, nonland permanent with mana value 1 or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MOLTEN_COLLAPSE, "Molten Collapse", "{B}{R}")
        .modal(vec![
            (
                vec![TargetSpec::object(creature_or_planeswalker())],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(
                    nonland_permanent()
                        .not_type(CardType::Creature)
                        .max_mana_value(1),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
        ])
        // Rules 700.2d / 700.11: "you may choose both instead".
        .choosing_more_if(Condition::descended_this_turn(), 1, 2)
}
