use crate::ids::LAVA_BURST;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::state::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Lava Burst: Lava Burst deals X damage to any target. If Lava Burst would deal damage to a creature, that damage can't be prevented or dealt instead to another permanent or player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAVA_BURST, "Lava Burst", "{X}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::rule_about(Objects::This, |it| StaticAbility::DamageCantBePrevented {
                from: Some(it),
                to: Some(ObjectFilter::creature()),
                combat_only: false,
                or_redirected: true,
            }),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        ]),
    )
}
