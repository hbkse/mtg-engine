use crate::ids::IRON_VERDICT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Iron Verdict: Iron Verdict deals 5 damage to target tapped creature.
// Foretell {W}
pub fn card() -> CardDefinition {
    CardDefinition::instant(IRON_VERDICT, "Iron Verdict", "{2}{W}")
        .with_ability(Ability::foretell("{W}"))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(5),
            },
        )
}
