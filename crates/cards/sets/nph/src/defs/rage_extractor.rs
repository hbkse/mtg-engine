use crate::ids::RAGE_EXTRACTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rage Extractor: ({R/P} can be paid with either {R} or 2 life.)
// Whenever you cast a spell with {H} in its mana cost, this artifact deals damage equal to that spell's mana value to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RAGE_EXTRACTOR, "Rage Extractor", "{4}{R/P}").with_ability(
        // Rule 107.4f.
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().phyrexian_mana_in_cost()),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaValue,
                },
            },
        )
        .with_text("Whenever you cast a spell with {H} in its mana cost, this artifact deals damage equal to that spell's mana value to any target."),
    )
}
