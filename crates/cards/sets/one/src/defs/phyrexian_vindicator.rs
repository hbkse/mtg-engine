use crate::ids::PHYREXIAN_VINDICATOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Phyrexian Vindicator: Flying
// If damage would be dealt to this creature, prevent that damage. When damage is prevented this way, this creature deals that much damage to any other target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_VINDICATOR,
        "Phyrexian Vindicator",
        "{W}{W}{W}{W}",
        &["Phyrexian", "Horror"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 615.5: "When damage is prevented this way" is a reflexive
    // trigger (603.12) with the damage prevented as its amount; 615.12:
    // unpreventable damage isn't.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        from: None,
        to_player: None,
        amount: Default::default(),
        then: Some(Box::new(Effect::when(
            Condition::AmountAtLeast {
                amount: Amount::PreventedThisWay,
                n: 1,
            },
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::any_other_target(ObjectFilter::attached_self())],
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::EventAmount,
                }),
            },
        ))),
    }))
}
