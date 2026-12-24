use crate::helpers::*;
use crate::ids::SAHAGIN;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Sahagin: Whenever you cast a noncreature spell, if at least four mana was spent to cast it, put a +1/+1 counter on this creature and it can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAHAGIN, "Sahagin", "{1}{U}", &["Merfolk", "Warrior"], 1, 3)
        .with_ability(
            Ability::triggered_if(
                Trigger::casts(Who::You, noncreature_spell()),
                Condition::AmountAtLeast {
                    amount: mana_spent_on(Objects::Triggering),
                    n: 4,
                },
                vec![],
                Effect::seq(vec![
                    plus_one_counter_on(Objects::This),
                    Effect::restrict(Objects::This, Restriction::CantBeBlocked),
                ]),
            )
            .with_text("Whenever you cast a noncreature spell, if at least four mana was spent to cast it, put a +1/+1 counter on this creature and it can't be blocked this turn."),
        )
}
