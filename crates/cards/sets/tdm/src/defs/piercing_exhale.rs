use crate::helpers::*;
use crate::ids::PIERCING_EXHALE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Piercing Exhale: As an additional cost to cast this spell, you may behold a Dragon. (You may choose a Dragon you control or reveal a Dragon card from your hand.)
// Target creature you control deals damage equal to its power to target creature or planeswalker. If a Dragon was beheld, surveil 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PIERCING_EXHALE, "Piercing Exhale", "{1}{G}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::Behold {
            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Dragon"),
            count: 1,
            exile: false,
        }))
        .spell(
            vec![
                TargetSpec::object(creatures_you_control()),
                TargetSpec::creature_or_planeswalker().separate_word(),
            ],
            Effect::seq(vec![
                deals_its(0, 1, Quantity::Power),
                Effect::when(Condition::AdditionalCostPaid, Effect::surveil(2)),
            ]),
        )
}
