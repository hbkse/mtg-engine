use crate::helpers::*;
use crate::ids::CIRCLE_OF_DESPAIR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Circle of Despair: {1}, Sacrifice a creature: The next time a source of your choice would deal damage to any target this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CIRCLE_OF_DESPAIR, "Circle of Despair", "{1}{W}{B}").with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![TargetSpec::any_target()],
            DamageShield::to(DamageTo::Target(0))
                .next_time()
                .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
        )
        .with_text("{1}, Sacrifice a creature: The next time a source of your choice would deal damage to any target this turn, prevent that damage."),
    )
}
