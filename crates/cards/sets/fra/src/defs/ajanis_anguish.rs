use crate::helpers::*;
use crate::ids::AJANIS_ANGUISH;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ajani's Anguish: When this enchantment enters, it deals X damage to any target. Creatures you control have trample.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AJANIS_ANGUISH, "Ajani's Anguish", "{X}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                },
            )
            .with_text("When this enchantment enters, it deals X damage to any target."),
        )
        .with_ability(Ability::grant(creatures_you_control(), Trample))
}
