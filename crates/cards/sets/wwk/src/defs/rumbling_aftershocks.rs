use crate::ids::RUMBLING_AFTERSHOCKS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rumbling Aftershocks: Whenever you cast a kicked spell, you may have this enchantment deal damage to any target equal to the number of times that spell was kicked.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RUMBLING_AFTERSHOCKS, "Rumbling Aftershocks", "{4}{R}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().kicked()),
            vec![TargetSpec::any_target()],
            Effect::Optional {
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::TimesKicked,
                    },
                }),
            },
        )
        .with_text(
            "Whenever you cast a kicked spell, you may have this enchantment deal damage to any target equal to the number of times that spell was kicked.",
        ),
    )
}
