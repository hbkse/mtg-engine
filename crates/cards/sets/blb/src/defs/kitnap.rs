use crate::helpers::*;
use crate::ids::KITNAP;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::ObjectFilter;

// Kitnap: Gift a card (You may promise an opponent a gift as you cast this spell. If you do, when it enters, they draw a card.)
// Enchant creature
// When this Aura enters, tap enchanted creature. If the gift wasn't promised, put three stun counters on it.
// You control enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(KITNAP, "Kitnap", "{2}{U}{U}", ObjectFilter::creature())
        .gift(Gift::Card)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    Effect::Tap(Objects::Attached),
                    Effect::when(
                        Condition::Not(Box::new(Condition::GiftPromised)),
                        put_counters_amount(),
                    ),
                ]),
            )
            .with_text("When this Aura enters, tap enchanted creature. If the gift wasn't promised, put three stun counters on it."),
        )
        .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}

fn put_counters_amount() -> Effect {
    Effect::PutCounters {
        on: Objects::Attached,
        counter: stun(),
        count: Amount::Fixed(3),
    }
}
