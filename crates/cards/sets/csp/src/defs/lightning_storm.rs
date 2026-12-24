use crate::helpers::*;
use crate::ids::LIGHTNING_STORM;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lightning Storm: Lightning Storm deals X damage to any target, where X is 3 plus the number of charge counters on Lightning Storm.
// Discard a land card: Put two charge counters on Lightning Storm. You may choose a new target for it. Any player may activate this ability but only if Lightning Storm is on the stack.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIGHTNING_STORM, "Lightning Storm", "{1}{R}{R}")
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Plus(Box::new(charge_counters()), 3),
            },
        )
        .with_ability(
            Ability::Activated(
                ActivatedAbility {
                    // Rule 602.2a: whoever activates it chooses the target.
                    activator: Activator::AnyPlayer,
                    ..ActivatedAbility::new(
                        vec![Cost::DiscardMatching(ObjectFilter::card_in_hand().with_type(CardType::Land))],
                        vec![],
                        Effect::seq(vec![
                            put_counters(Objects::This, named("charge"), 2),
                            Effect::ChangeAnyTargetsOfTarget {
                                target: Objects::This,
                            },
                        ]),
                    )
                }
                .on_stack(),
            )
            .with_text("Discard a land card: Put two charge counters on Lightning Storm. You may choose a new target for it. Any player may activate this ability but only if Lightning Storm is on the stack."),
        )
}
