use crate::ids::MAGIC_MISSILE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Magic Missile: This spell can't be countered.
// Magic Missile deals 3 damage divided as you choose among one, two, or three targets.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAGIC_MISSILE, "Magic Missile", "{1}{R}{R}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::any_target().divided_among_at_most(3, 3)],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
}
