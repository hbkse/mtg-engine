use crate::helpers::*;
use crate::ids::GOBLIN_RAZERUNNERS;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Razerunners: {1}{R}, Sacrifice a land: Put a +1/+1 counter on this creature.
// At the beginning of your end step, you may have this creature deal damage equal to the number of +1/+1 counters on it to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_RAZERUNNERS,
        "Goblin Razerunners",
        "{2}{R}{R}",
        &["Goblin", "Warrior"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{R}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("{1}{R}, Sacrifice a land: Put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::player_or_planeswalker()],
            Effect::Optional {
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                    },
                }),
            },
        )
        .with_text("At the beginning of your end step, you may have this creature deal damage equal to the number of +1/+1 counters on it to target player or planeswalker."),
    )
}
