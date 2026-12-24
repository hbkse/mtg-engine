use crate::ids::MANA_CANNONS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mana Cannons: Whenever you cast a multicolored spell, this enchantment deals X damage to any target, where X is the number of colors that spell is.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MANA_CANNONS, "Mana Cannons", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().multicolored()),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ColorCount,
                },
            },
        )
        .with_text("Whenever you cast a multicolored spell, this enchantment deals X damage to any target, where X is the number of colors that spell is."),
    )
}
