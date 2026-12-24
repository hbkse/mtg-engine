use crate::ids::HYPERIONS_ATOMIC_VISION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Hyperion's Atomic Vision: As an additional cost to cast this spell, you may behold a Hero. (You may choose a Hero you control or reveal a Hero card from your hand.)
// Destroy target tapped creature. If a Hero was beheld, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        HYPERIONS_ATOMIC_VISION,
        "Hyperion's Atomic Vision",
        "{1}{W}",
    )
    .with_ability(Ability::OptionalAdditionalCost(Cost::Behold {
        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Hero"),
        count: 1,
        exile: false,
    }))
    .spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(Condition::AdditionalCostPaid, Effect::scry(2)),
        ]),
    )
}
