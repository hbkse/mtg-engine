use crate::helpers::*;
use crate::ids::VENGEANCE_MISSION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vengeance Mission: Whenever a creature dies, put a quest counter on this enchantment. Target opponent loses 1 life. That player loses 2 life instead if there are seven or more quest counters on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VENGEANCE_MISSION, "Vengeance Mission", "{2}{B}").with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature()),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                put_counters(Objects::This, named("quest"), 1),
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::IfElse {
                        condition: Box::new(Condition::AmountAtLeast {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(named("quest")),
                            },
                            n: 7,
                        }),
                        then: Box::new(Amount::Fixed(2)),
                        otherwise: Box::new(Amount::Fixed(1)),
                    },
                },
            ]),
        )
        .with_text("Whenever a creature dies, put a quest counter on this enchantment. Target opponent loses 1 life. That player loses 2 life instead if there are seven or more quest counters on this enchantment."),
    )
}
