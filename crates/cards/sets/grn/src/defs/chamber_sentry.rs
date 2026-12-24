use crate::helpers::*;
use crate::ids::CHAMBER_SENTRY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chamber Sentry: This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.
// {X}, {T}, Remove X +1/+1 counters from this creature: It deals X damage to any target.
// {W}{U}{B}{R}{G}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHAMBER_SENTRY, "Chamber Sentry", "{X}", &["Construct"], 0, 0)
        .also_type(CardType::Artifact)
        .with_ability(converge_counters())
        .with_ability(
            Ability::activated(
                vec![
                    mana("{X}"),
                    Cost::Tap,
                    Cost::remove_counters_from(ObjectFilter::attached_self(), mtg_engine_core::object::CounterKind::PlusOnePlusOne, Amount::X),
                ],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                },
            )
            .with_text("{X}, {T}, Remove X +1/+1 counters from this creature: It deals X damage to any target."),
        )
        .with_ability(graveyard_ability(
            vec![mana("{W}{U}{B}{R}{G}")],
            Effect::ReturnToHand(Objects::This),
            None,
            "{W}{U}{B}{R}{G}: Return this card from your graveyard to your hand.",
        ))
}
