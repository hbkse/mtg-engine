use crate::ids::ISOLATION_ZONE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Isolation Zone: When this enchantment enters, exile target creature or enchantment an opponent controls until this enchantment leaves the battlefield. (That permanent returns under its owner's control.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ISOLATION_ZONE, "Isolation Zone", "{2}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Creature)
                    .with_type(CardType::Enchantment)
                    .opponent_controls(),
            )],
            // Rule 610.3: until this enchantment leaves the battlefield.
            Effect::ExileUntilLeaves {
                what: Objects::Target(0),
                until: Objects::This,
            },
        )
        .with_text("When this enchantment enters, exile target creature or enchantment an opponent controls until this enchantment leaves the battlefield. (That permanent returns under its owner's control.)"),
    )
}
