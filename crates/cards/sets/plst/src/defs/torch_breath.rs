use crate::ids::TORCH_BREATH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color::Blue;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Torch Breath: This spell costs {2} less to cast if it targets a blue permanent.
// This spell can't be countered.
// Torch Breath deals X damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TORCH_BREATH, "Torch Breath", "{X}{R}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).color(Blue),
            }),
        })
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
}
