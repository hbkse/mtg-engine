use crate::helpers::*;
use crate::ids::MIDNIGHT_OIL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Midnight Oil: This enchantment enters with seven hour counters on it.
// At the beginning of your draw step, draw an additional card and remove two hour counters from this enchantment.
// Your maximum hand size is equal to the number of hour counters on this enchantment.
// Whenever you discard a card, you lose 1 life.
pub fn card() -> CardDefinition {
    let hour = || CounterKind::Named("hour".into());
    CardDefinition::enchantment(MIDNIGHT_OIL, "Midnight Oil", "{2}{B}{B}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: hour(),
            count: Amount::Fixed(7),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Draw, Who::You),
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::RemoveCounters {
                        from: Objects::This,
                        counter: hour(),
                        count: Amount::Fixed(2),
                    },
                ]),
            )
            .with_text("At the beginning of your draw step, draw an additional card and remove two hour counters from this enchantment."),
        )
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::You,
            ability: Box::new(StaticAbility::MaximumHandSize(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(hour()),
            })),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::discards(Who::You),
                vec![],
                lose(1, PlayerRef::Controller),
            )
            .with_text("Whenever you discard a card, you lose 1 life."),
        )
}
