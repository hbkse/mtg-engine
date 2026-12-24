use crate::ids::LION_HEART;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lion Heart: When this Equipment enters, it deals 2 damage to any target.
// Equipped creature gets +2/+1.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(LION_HEART, "Lion Heart", "{4}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("When this Equipment enters, it deals 2 damage to any target."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
}
