use crate::ids::KAERVEKS_TORCH;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Kaervek's Torch: As long as Kaervek's Torch is on the stack, spells that target it cost {2} more to cast.
// Kaervek's Torch deals X damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KAERVEKS_TORCH, "Kaervek's Torch", "{X}{R}")
        .with_ability(Ability::as_long_as(
            Condition::this_spell_on_the_stack(),
            StaticAbility::TargetingThisCostsMore {
                casters: Who::Any,
                amount: 2,
            },
        ))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
}
