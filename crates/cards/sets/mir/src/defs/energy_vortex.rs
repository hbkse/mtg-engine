use crate::helpers::*;
use crate::ids::ENERGY_VORTEX;
use mtg_engine_core::ability::{Ability, ActivatedAbility, EnterChoiceKind, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::turn::Step;

// Energy Vortex: As this enchantment enters, choose an opponent.
// At the beginning of your upkeep, remove all vortex counters from this enchantment.
// At the beginning of the chosen player's upkeep, this enchantment deals 3 damage to that player unless they pay {1} for each vortex counter on this enchantment.
// {X}: Put X vortex counters on this enchantment. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENERGY_VORTEX, "Energy Vortex", "{3}{U}{U}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: named("vortex"),
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("vortex")),
                    },
                },
            )
            .with_text("At the beginning of your upkeep, remove all vortex counters from this enchantment."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins_of(Step::Upkeep, PlayerRef::ChosenPlayer),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::ChosenPlayer,
                    cost: ResolutionCost::ManaAmount {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("vortex")),
                        },
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ChosenPlayer),
                        amount: Amount::Fixed(3),
                    })),
                },
            )
            .with_text("At the beginning of the chosen player's upkeep, this enchantment deals 3 damage to that player unless they pay {1} for each vortex counter on this enchantment."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::All(vec![
                    Condition::YourTurn,
                    Condition::DuringStep(Step::Upkeep),
                ])),
                ..ActivatedAbility::new(
                    vec![mana("{X}")],
                    vec![],
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: named("vortex"),
                        count: Amount::X,
                    },
                )
            })
            .with_text("{X}: Put X vortex counters on this enchantment. Activate only during your upkeep."),
        )
}
