use crate::helpers::*;
use crate::ids::SKARRGAN_HELLKITE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skarrgan Hellkite: Riot (This creature enters with your choice of a +1/+1 counter or haste.)
// Flying
// {3}{R}: This creature deals 2 damage divided as you choose among one or two targets. Activate only if this creature has a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKARRGAN_HELLKITE,
        "Skarrgan Hellkite",
        "{3}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_ability(Ability::riot())
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().with_counter(CounterKind::PlusOnePlusOne),
            }),
            ..ActivatedAbility::new(
                vec![mana("{3}{R}")],
                vec![TargetSpec::any_target().divided_among_at_most(2, 2)],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Listings,
                },
            )
        })
        .with_text("{3}{R}: This creature deals 2 damage divided as you choose among one or two targets. Activate only if this creature has a +1/+1 counter on it."),
    )
}
