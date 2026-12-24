use crate::ids::OSSEOUS_EXHALE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Osseous Exhale: As an additional cost to cast this spell, you may behold a Dragon. (You may choose a Dragon you control or reveal a Dragon card from your hand.)
// Osseous Exhale deals 5 damage to target attacking or blocking creature. If a Dragon was beheld, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OSSEOUS_EXHALE, "Osseous Exhale", "{1}{W}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::Behold {
            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Dragon"),
            count: 1,
            exile: false,
        }))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::seq(vec![
                Effect::damage(5, 0),
                Effect::when(Condition::AdditionalCostPaid, Effect::gain_life(2)),
            ]),
        )
}
