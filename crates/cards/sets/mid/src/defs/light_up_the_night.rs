use crate::ids::LIGHT_UP_THE_NIGHT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Light Up the Night: Light Up the Night deals X damage to any target. It deals X plus 1 damage instead if that target is a creature or planeswalker.
// Flashback—{3}{R}, Remove X loyalty counters from among planeswalkers you control. If you cast this spell this way, X can't be 0. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LIGHT_UP_THE_NIGHT, "Light Up the Night", "{X}{R}")
        .spell(
            vec![TargetSpec::any_target()],
            // "... instead": a self-replacement (rule 614.15).
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::IfElse {
                    condition: Box::new(Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent()
                            .any_type(&[CardType::Creature, CardType::Planeswalker]),
                    }),
                    then: Box::new(Amount::Plus(Box::new(Amount::X), 1)),
                    otherwise: Box::new(Amount::X),
                },
            },
        )
        .with_ability(Ability::flashback("{3}{R}"))
        // Rules 107.3a / 122.1: X is announced as it's cast.
        .with_ability(Ability::FlashbackAdditionalCost(
            Cost::remove_counters_from(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .you_control(),
                CounterKind::Loyalty,
                Amount::X,
            ),
        ))
        // Rules 107.3a / 601.2b: "X can't be 0" with flashback, judged with
        // the costs announced.
        .with_ability(Ability::CastOnly(Condition::Any(vec![
            Condition::Not(Box::new(Condition::AlternativeCostPaid(
                AlternativeCost::Flashback,
            ))),
            Condition::AmountAtLeast {
                amount: Amount::X,
                n: 1,
            },
        ])))
}
