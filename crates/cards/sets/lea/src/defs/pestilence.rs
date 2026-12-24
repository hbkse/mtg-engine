use crate::helpers::*;
use crate::ids::PESTILENCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Pestilence: At the beginning of the end step, if no creatures are on the battlefield, sacrifice this enchantment.
// {B}: This enchantment deals 1 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PESTILENCE, "Pestilence", "{2}{B}{B}")
        .with_ability(
            // Rule 603.4: an intervening "if" clause.
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: count(ObjectFilter::creature()),
                    n: 1,
                })),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("At the beginning of the end step, if no creatures are on the battlefield, sacrifice this enchantment."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{B}")],
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![
                        DamageTo::Each(ObjectFilter::creature()),
                        DamageTo::Players(PlayerRef::EachPlayer),
                    ]),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("{B}: This enchantment deals 1 damage to each creature and each player."),
        )
}
