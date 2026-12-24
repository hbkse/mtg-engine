use crate::ids::MOLTEN_EXHALE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Molten Exhale: You may cast this spell as though it had flash if you behold a Dragon as an additional cost to cast it. (To behold a Dragon, choose a Dragon you control or reveal a Dragon card from your hand.)
// Molten Exhale deals 4 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MOLTEN_EXHALE, "Molten Exhale", "{1}{R}")
        // Rules 118.8b / 601.3c: beholding is an optional additional cost,
        // and paying it lets the spell be cast as though it had flash.
        .with_ability(Ability::OptionalAdditionalCost(Cost::Behold {
            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Dragon"),
            count: 1,
            exile: false,
        }))
        .with_ability(Ability::FlashIf(Condition::AdditionalCostPaid))
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::damage(4, 0),
        )
}
