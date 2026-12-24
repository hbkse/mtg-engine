use crate::helpers::*;
use crate::ids::MOLTEN_REBUKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Molten Rebuke: Choose one or both —
// • Molten Rebuke deals 5 damage to target creature or planeswalker.
// • Destroy target Equipment.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MOLTEN_REBUKE, "Molten Rebuke", "{4}{R}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(creature_or_planeswalker())],
                    Effect::damage(5, 0),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().subtype("Equipment"),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
